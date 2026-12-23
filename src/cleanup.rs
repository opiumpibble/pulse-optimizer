//! Disk cleanup engine: analysis and safe deletion of temporary files.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use crate::format::{app_data_roaming, local_app_data, program_data, windows_dir};
use crate::win;

const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
const MAX_SCAN_SECS: u64 = 30; // Timeout for scan operations

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CleanupId {
    UserTemp,
    WindowsTemp,
    WindowsUpdate,
    Prefetch,
    RecycleBin,
    ErrorReports,
    BrowserCache,
    ShaderCache,
}

#[derive(Clone, Copy)]
pub struct CatDef {
    pub id: CleanupId,
    pub name: &'static str,
    pub desc: &'static str,
    pub needs_admin: bool,
}

pub fn definitions() -> Vec<CatDef> {
    vec![
        CatDef {
            id: CleanupId::UserTemp,
            name: "User Temporary Files",
            desc: "Leftover installer files, updates, and app data in your Temp folder.",
            needs_admin: false,
        },
        CatDef {
            id: CleanupId::WindowsTemp,
            name: "Windows Temporary Files",
            desc: "Temporary files from Windows and services (C:\\Windows\\Temp).",
            needs_admin: true,
        },
        CatDef {
            id: CleanupId::WindowsUpdate,
            name: "Windows Update Cache",
            desc: "Downloaded and installed updates. Windows will re-download if needed.",
            needs_admin: true,
        },
        CatDef {
            id: CleanupId::Prefetch,
            name: "Prefetch Files",
            desc: "Application prefetch data (*.pf). Regenerates automatically.",
            needs_admin: true,
        },
        CatDef {
            id: CleanupId::RecycleBin,
            name: "Recycle Bin",
            desc: "Deleted files still taking up space on your drives.",
            needs_admin: false,
        },
        CatDef {
            id: CleanupId::ErrorReports,
            name: "Error Reports & Memory Dumps",
            desc: "Windows error logs, CrashDumps, and memory dumps (*.dmp).",
            needs_admin: false,
        },
        CatDef {
            id: CleanupId::BrowserCache,
            name: "Browser Cache",
            desc: "Cache from Edge, Chrome, Brave, and Firefox. Close browsers to free more space.",
            needs_admin: false,
        },
        CatDef {
            id: CleanupId::ShaderCache,
            name: "Graphics Shader Cache",
            desc: "DirectX and NVIDIA/AMD/Intel driver shader caches. Regenerates when using games or apps.",
            needs_admin: false,
        },
    ]
}

pub fn name_of(id: CleanupId) -> &'static str {
    definitions()
        .into_iter()
        .find(|d| d.id == id)
        .map(|d| d.name)
        .unwrap_or("Cleanup")
}

#[derive(Clone, Copy)]
enum Filter {
    All,
    Ext(&'static str),
}

impl Filter {
    fn matches(&self, name: &str) -> bool {
        match self {
            Filter::All => true,
            Filter::Ext(ext) => name
                .rsplit_once('.')
                .map(|(_, e)| e.eq_ignore_ascii_case(ext))
                .unwrap_or(false),
        }
    }
}

fn existing_dirs(candidates: Vec<PathBuf>) -> Vec<PathBuf> {
    candidates.into_iter().filter(|p| p.is_dir()).collect()
}

fn browser_cache_dirs() -> Vec<PathBuf> {
    let local = local_app_data();
    let mut dirs: Vec<PathBuf> = Vec::new();

    // Navegadores basados en Chromium
    let chromium_roots = [
        local.join("Microsoft").join("Edge").join("User Data"),
        local.join("Google").join("Chrome").join("User Data"),
        local
            .join("BraveSoftware")
            .join("Brave-Browser")
            .join("User Data"),
        local.join("Vivaldi").join("User Data"),
        local.join("Yandex").join("YandexBrowser").join("User Data"),
    ];
    for root in chromium_roots {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let profile = entry.path();
            if !profile.is_dir() {
                continue;
            }
            let pname = entry.file_name().to_string_lossy().to_string();
            let is_profile =
                pname == "Default" || pname.starts_with("Profile ") || pname == "Guest Profile";
            if !is_profile {
                continue;
            }
            for sub in ["Cache", "Code Cache", "GPUCache"] {
                let dir = profile.join(sub);
                if dir.is_dir() {
                    dirs.push(dir);
                }
            }
        }
    }

    // Firefox
    let ff_root = local.join("Mozilla").join("Firefox").join("Profiles");
    if let Ok(entries) = std::fs::read_dir(&ff_root) {
        for entry in entries.flatten() {
            let profile = entry.path();
            if !profile.is_dir() {
                continue;
            }
            for sub in ["cache2", "startupCache", "thumbnails"] {
                let dir = profile.join(sub);
                if dir.is_dir() {
                    dirs.push(dir);
                }
            }
        }
    }

    // Opera (perfil estable)
    let opera = local.join("Opera Software");
    if let Ok(entries) = std::fs::read_dir(&opera) {
        for entry in entries.flatten() {
            let profile = entry.path();
            if !profile.is_dir() {
                continue;
            }
            for sub in ["Cache", "Code Cache", "GPUCache"] {
                let dir = profile.join(sub);
                if dir.is_dir() {
                    dirs.push(dir);
                }
            }
        }
    }

    dirs.sort();
    dirs.dedup();
    dirs
}

fn shader_cache_dirs() -> Vec<PathBuf> {
    let local = local_app_data();
    existing_dirs(vec![
        local.join("D3DSCache"),
        local.join("NVIDIA").join("DXCache"),
        local.join("NVIDIA").join("GLCache"),
        local.join("AMD").join("DxCache"),
        local.join("AMD").join("GLCache"),
        local.join("Intel").join("ShaderCache"),
    ])
}

fn memory_dump_path() -> PathBuf {
    windows_dir().join("MEMORY.DMP")
}

fn dirs_for(id: CleanupId) -> (Vec<PathBuf>, Filter) {
    match id {
        CleanupId::UserTemp => {
            let temp = std::env::var_os("TEMP")
                .map(PathBuf::from)
                .unwrap_or_else(|| local_app_data().join("Temp"));
            (existing_dirs(vec![temp]), Filter::All)
        }
        CleanupId::WindowsTemp => (existing_dirs(vec![windows_dir().join("Temp")]), Filter::All),
        CleanupId::WindowsUpdate => {
            let sd = windows_dir().join("SoftwareDistribution");
            (
                existing_dirs(vec![sd.join("Download"), sd.join("DeliveryOptimization")]),
                Filter::All,
            )
        }
        CleanupId::Prefetch => (
            existing_dirs(vec![windows_dir().join("Prefetch")]),
            Filter::Ext("pf"),
        ),
        CleanupId::RecycleBin => (Vec::new(), Filter::All),
        CleanupId::ErrorReports => {
            let local_wer = local_app_data()
                .join("Microsoft")
                .join("Windows")
                .join("WER");
            let prog_wer = program_data().join("Microsoft").join("Windows").join("WER");
            let win = windows_dir();
            // Todas las carpetas usan el mismo filtro (todos los archivos); Minidump se filtra aparte.
            (
                existing_dirs(vec![
                    local_wer.join("ReportArchive"),
                    local_wer.join("ReportQueue"),
                    prog_wer.join("ReportArchive"),
                    prog_wer.join("ReportQueue"),
                    local_app_data().join("CrashDumps"),
                ]),
                Filter::All,
            )
        }
        CleanupId::BrowserCache => (browser_cache_dirs(), Filter::All),
        CleanupId::ShaderCache => (shader_cache_dirs(), Filter::All),
    }
}

/// Recorre `dir` sin seguir enlaces simbólicos ni puntos de unión, invocando `f` por archivo.
fn walk_files(dir: &Path, filter: &Filter, depth: u32, f: &mut dyn FnMut(&Path, u64)) {
    if depth > 28 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                continue;
            }
        }
        if meta.is_dir() {
            walk_files(&path, filter, depth + 1, f);
        } else if meta.is_file() {
            let fname = entry.file_name();
            if filter.matches(&fname.to_string_lossy()) {
                f(&path, meta.len());
            }
        }
    }
}

fn remove_file_force(path: &Path) -> bool {
    if std::fs::remove_file(path).is_ok() {
        return true;
    }
    if let Ok(meta) = std::fs::symlink_metadata(path) {
        if meta.is_file() {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = std::fs::set_permissions(path, perms);
                return std::fs::remove_file(path).is_ok();
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// API síncrona
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ScanResult {
    pub files: u64,
    pub bytes: u64,
    pub error: Option<String>,
}

pub fn scan(id: CleanupId, progress: &mut dyn FnMut(u64, u64)) -> ScanResult {
    if id == CleanupId::RecycleBin {
        return match win::recycle_bin_info() {
            Ok((bytes, items)) => ScanResult {
                files: items,
                bytes,
                error: None,
            },
            Err(e) => ScanResult {
                files: 0,
                bytes: 0,
                error: Some(e),
            },
        };
    }

    let (dirs, filter) = dirs_for(id);
    let mut files = 0u64;
    let mut bytes = 0u64;
    let mut last_emit = Instant::now();
    let scan_start = Instant::now();
    for dir in &dirs {
        walk_files(dir, &filter, 0, &mut |_path, len| {
            // Check for timeout
            if scan_start.elapsed().as_secs() > MAX_SCAN_SECS {
                return;
            }
            files += 1;
            bytes += len;
            if last_emit.elapsed() >= Duration::from_millis(90) {
                progress(files, bytes);
                last_emit = Instant::now();
            }
        });
        // Check timeout between directories
        if scan_start.elapsed().as_secs() > MAX_SCAN_SECS {
            return ScanResult {
                files,
                bytes,
                error: Some("Scan timed out".to_string()),
            };
        }
    }

    if id == CleanupId::ErrorReports {
        // Volcados de memoria del sistema
        let minidump = windows_dir().join("Minidump");
        walk_files(&minidump, &Filter::Ext("dmp"), 0, &mut |_p, len| {
            files += 1;
            bytes += len;
        });
        if let Ok(meta) = std::fs::symlink_metadata(memory_dump_path()) {
            if meta.is_file() {
                files += 1;
                bytes += meta.len();
            }
        }
    }

    progress(files, bytes);
    ScanResult {
        files,
        bytes,
        error: None,
    }
}

#[derive(Clone, Debug)]
pub struct CleanResult {
    pub files: u64,
    pub bytes: u64,
    pub skipped: u64,
    pub error: Option<String>,
}

pub fn clean(id: CleanupId, progress: &mut dyn FnMut(u64, u64, u64)) -> CleanResult {
    if id == CleanupId::RecycleBin {
        let (old_bytes, old_items) = win::recycle_bin_info().unwrap_or((0, 0));
        return match win::empty_recycle_bin() {
            Ok(_) => CleanResult {
                files: old_items,
                bytes: old_bytes,
                skipped: 0,
                error: None,
            },
            Err(e) => CleanResult {
                files: 0,
                bytes: 0,
                skipped: old_items,
                error: Some(e),
            },
        };
    }

    let (dirs, filter) = dirs_for(id);
    let mut files = 0u64;
    let mut bytes = 0u64;
    let mut skipped = 0u64;
    let mut last_emit = Instant::now();
    let clean_start = Instant::now();
    let mut handle_file =
        |path: &Path, len: u64, files: &mut u64, bytes: &mut u64, skipped: &mut u64| {
            if clean_start.elapsed().as_secs() > MAX_SCAN_SECS {
                return;
            }
            if remove_file_force(path) {
                *files += 1;
                *bytes += len;
            } else {
                *skipped += 1;
            }
            if last_emit.elapsed() >= Duration::from_millis(90) {
                progress(*files, *bytes, *skipped);
                last_emit = Instant::now();
            }
        };

    for dir in &dirs {
        walk_files(dir, &filter, 0, &mut |path, len| {
            if clean_start.elapsed().as_secs() > MAX_SCAN_SECS {
                return;
            }
            handle_file(path, len, &mut files, &mut bytes, &mut skipped);
        });
        if clean_start.elapsed().as_secs() > MAX_SCAN_SECS {
            return CleanResult {
                files,
                bytes,
                skipped,
                error: Some("Clean timed out".to_string()),
            };
        }
    }

    if id == CleanupId::ErrorReports {
        let minidump = windows_dir().join("Minidump");
        walk_files(&minidump, &Filter::Ext("dmp"), 0, &mut |path, len| {
            handle_file(path, len, &mut files, &mut bytes, &mut skipped);
        });
        let dump = memory_dump_path();
        if let Ok(meta) = std::fs::symlink_metadata(&dump) {
            if meta.is_file() {
                handle_file(&dump, meta.len(), &mut files, &mut bytes, &mut skipped);
            }
        }
    }

    progress(files, bytes, skipped);
    CleanResult {
        files,
        bytes,
        skipped,
        error: None,
    }
}

// ---------------------------------------------------------------------------
// Mensajes para trabajos en segundo plano
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub enum CleanupMsg {
    ScanStarted(CleanupId),
    ScanProgress {
        id: CleanupId,
        files: u64,
        bytes: u64,
    },
    ScanDone {
        id: CleanupId,
        files: u64,
        bytes: u64,
        error: Option<String>,
    },
    CleanStarted(Vec<CleanupId>),
    CleanProgress {
        id: CleanupId,
        files: u64,
        bytes: u64,
        skipped: u64,
    },
    CleanDone {
        id: CleanupId,
        files: u64,
        bytes: u64,
        skipped: u64,
        error: Option<String>,
    },
    AllDone,
}

pub fn spawn_scan(ids: Vec<CleanupId>, tx: Sender<CleanupMsg>, ctx: egui::Context) {
    std::thread::spawn(move || {
        for id in ids {
            let _ = tx.send(CleanupMsg::ScanStarted(id));
            ctx.request_repaint();
            let progress_tx = tx.clone();
            let progress_ctx = ctx.clone();
            let result = scan(id, &mut |files, bytes| {
                let _ = progress_tx.send(CleanupMsg::ScanProgress { id, files, bytes });
                progress_ctx.request_repaint();
            });
            let _ = tx.send(CleanupMsg::ScanDone {
                id,
                files: result.files,
                bytes: result.bytes,
                error: result.error,
            });
            ctx.request_repaint();
        }
        let _ = tx.send(CleanupMsg::AllDone);
        ctx.request_repaint();
    });
}

pub fn spawn_clean(ids: Vec<CleanupId>, tx: Sender<CleanupMsg>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let _ = tx.send(CleanupMsg::CleanStarted(ids.clone()));
        ctx.request_repaint();
        for id in ids {
            let progress_tx = tx.clone();
            let progress_ctx = ctx.clone();
            let result = clean(id, &mut |files, bytes, skipped| {
                let _ = progress_tx.send(CleanupMsg::CleanProgress {
                    id,
                    files,
                    bytes,
                    skipped,
                });
                progress_ctx.request_repaint();
            });
            let _ = tx.send(CleanupMsg::CleanDone {
                id,
                files: result.files,
                bytes: result.bytes,
                skipped: result.skipped,
                error: result.error,
            });
            ctx.request_repaint();
        }
        let _ = tx.send(CleanupMsg::AllDone);
        ctx.request_repaint();
    });
}
