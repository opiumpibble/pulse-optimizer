//! Llamadas nativas de Windows (FFI mínimo, sin dependencias pesadas).

use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::process::{Command, Output};

use crate::i18n::tr;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[repr(C)]
struct ShQueryRbInfo {
    cb_size: u32,
    size: i64,
    num_items: i64,
}

#[link(name = "shell32")]
extern "system" {
    fn IsUserAnAdmin() -> i32;
    fn SHEmptyRecycleBinW(hwnd: *mut c_void, root: *const u16, flags: u32) -> i32;
    fn SHQueryRecycleBinW(root: *const u16, info: *mut ShQueryRbInfo) -> i32;
    fn ShellExecuteW(
        hwnd: *mut c_void,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show_cmd: i32,
    ) -> isize;
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn SetProcessWorkingSetSize(handle: *mut c_void, min: usize, max: usize) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: *mut c_void,
        attribute: u32,
        value: *const c_void,
        size: u32,
    ) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// ¿El proceso actual tiene privilegios de administrador?
pub fn is_admin() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}

/// (bytes, elementos) de la papelera de reciclaje.
pub fn recycle_bin_info() -> Result<(u64, u64), String> {
    let mut info = ShQueryRbInfo {
        cb_size: std::mem::size_of::<ShQueryRbInfo>() as u32,
        size: 0,
        num_items: 0,
    };
    let hr = unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) };
    if hr < 0 {
        return Err(tr(crate::i18n::Tr::RecycleBinQueryFailed)
            .replace("{:08X}", &format!("{:08X}", hr as u32))
            .to_string());
    }
    Ok((info.size.max(0) as u64, info.num_items.max(0) as u64))
}

/// Vacía la papelera de reciclaje en todas las unidades, sin diálogos.
pub fn empty_recycle_bin() -> Result<(), String> {
    const SHERB_NOCONFIRMATION: u32 = 0x1;
    const SHERB_NOPROGRESSUI: u32 = 0x2;
    const SHERB_NOSOUND: u32 = 0x4;
    let hr = unsafe {
        SHEmptyRecycleBinW(
            std::ptr::null_mut(),
            std::ptr::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
    };
    if hr >= 0 {
        Ok(())
    } else {
        Err(tr(crate::i18n::Tr::RecycleBinEmptyFailed)
            .replace("{:08X}", &format!("{:08X}", hr as u32))
            .to_string())
    }
}

/// Procesos que nunca deben tocarse (ni para liberar memoria ni para finalizar).
pub fn is_protected_process(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    let n = n.strip_suffix(".exe").unwrap_or(&n);
    matches!(
        n,
        "system"
            | "system idle process"
            | "registry"
            | "memory compression"
            | "secure system"
            | "smss"
            | "csrss"
            | "wininit"
            | "services"
            | "lsass"
            | "winlogon"
            | "fontdrvhost"
            | "dwm"
            | "audiodg"
            | "msmpeng"
            | "wudfhost"
    )
}

/// Recorta el "working set" (memoria física en uso) de los procesos indicados.
/// Devuelve cuántos procesos se optimizaron correctamente.
pub fn trim_working_sets(procs: &[(u32, String)], self_pid: u32) -> usize {
    const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
    const PROCESS_SET_QUOTA: u32 = 0x0100;
    const MIN_MEM_MB: u64 = 20; // Only trim processes using > 20MB
    let mut trimmed = 0usize;
    for (pid, name) in procs {
        if *pid <= 4 || *pid == self_pid || is_protected_process(name) {
            continue;
        }
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA, 0, *pid);
            if handle.is_null() {
                continue;
            }
            // Check memory usage before trimming
            let mut mem_counters: winapi::um::psapi::PROCESS_MEMORY_COUNTERS_EX =
                std::mem::zeroed();
            mem_counters.cb =
                std::mem::size_of::<winapi::um::psapi::PROCESS_MEMORY_COUNTERS_EX>() as u32;
            if winapi::um::psapi::GetProcessMemoryInfo(
                handle as *mut winapi::ctypes::c_void,
                &mut mem_counters as *mut _ as *mut _,
                std::mem::size_of::<winapi::um::psapi::PROCESS_MEMORY_COUNTERS_EX>() as u32,
            ) != 0
            {
                let mem_mb = (mem_counters.PrivateUsage / (1024 * 1024)) as usize;
                if mem_mb < MIN_MEM_MB as usize {
                    CloseHandle(handle);
                    continue; // Skip processes using less than 20MB
                }
            }
            let ok = SetProcessWorkingSetSize(handle, usize::MAX, usize::MAX);
            CloseHandle(handle);
            if ok != 0 {
                trimmed += 1;
            }
        }
    }
    trimmed
}

/// Relanza la aplicación elevada con UAC. Devuelve true si se lanzó correctamente.
pub fn relaunch_as_admin() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let args: Vec<String> = std::env::args()
        .skip(1)
        .map(|a| {
            if a.contains(' ') || a.contains('"') {
                format!("\"{}\"", a.replace('"', "\\\""))
            } else {
                a
            }
        })
        .collect();
    let params = args.join(" ");
    let verb = wide("runas");
    let file = wide(&exe.to_string_lossy());
    let params_w = wide(&params);
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            if params.is_empty() {
                std::ptr::null()
            } else {
                params_w.as_ptr()
            },
            std::ptr::null(),
            1, // SW_SHOWNORMAL
        )
    };
    result > 32
}

/// Fuerza la barra de título oscura en Windows 10 (1809+) y Windows 11.
pub fn set_dark_titlebar(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    let value: u32 = 1;
    let ptr = &value as *const u32 as *const c_void;
    unsafe {
        let hr = DwmSetWindowAttribute(hwnd as *mut c_void, 20, ptr, 4);
        if hr != 0 {
            DwmSetWindowAttribute(hwnd as *mut c_void, 19, ptr, 4);
        }
    }
}

/// Ejecuta un programa sin abrir ventana de consola.
pub fn run_hidden(program: &str, args: &[&str]) -> Result<Output, String> {
    Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| {
            tr(crate::i18n::Tr::HiddenExecFailed)
                .replace("{}", program)
                .replace("{}", &e.to_string())
                .to_string()
        })
}

fn base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Ejecuta un script de PowerShell (Windows PowerShell 5.1) y devuelve stdout en UTF-8.
pub fn run_powershell(script: &str) -> Result<String, String> {
    let full = format!(
        "$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[System.Text.Encoding]::UTF8; {}",
        script
    );
    let utf16: Vec<u8> = full.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let encoded = base64(&utf16);
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("No se pudo iniciar PowerShell: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if output.status.success() {
        Ok(stdout)
    } else {
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        Err(msg
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Error desconocido")
            .chars()
            .take(240)
            .collect())
    }
}

/// Extrae todos los GUID con formato 8-4-4-4-12 de un texto.
pub fn extract_guids(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 36 <= bytes.len() {
        let slice = &bytes[i..i + 36];
        let ok = slice.iter().enumerate().all(|(idx, &b)| {
            if matches!(idx, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        });
        if ok
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric())
            && (i + 36 == bytes.len() || !bytes[i + 36].is_ascii_alphanumeric())
        {
            let candidate: String = slice.iter().map(|&b| b as char).collect();
            out.push(candidate.to_ascii_lowercase());
            i += 36;
        } else {
            i += 1;
        }
    }
    out
}

/// Abre el Explorador de Windows en una carpeta.
pub fn open_folder(path: &std::path::Path) {
    let _ = Command::new("explorer.exe").arg(path).spawn();
}

// ---------------------------------------------------------------------------
// Temporizador (timer resolution) y selector de archivos
// ---------------------------------------------------------------------------

#[link(name = "ntdll")]
extern "system" {
    fn NtSetTimerResolution(desired: u32, set: u32, current: *mut u32) -> i32;
}

/// Establece la resolución del temporizador del sistema en intervalos de 100 ns.
/// `desired` en 100-ns units (p. ej. 5000 = 0.5 ms). Devuelve la resolución previa.
pub fn set_timer_resolution(desired: u32) -> Result<u32, String> {
    let mut current: u32 = 0;
    let status = unsafe { NtSetTimerResolution(desired, 1, &mut current) };
    if status >= 0 {
        Ok(current)
    } else {
        Err(format!("NtSetTimerResolution falló (status {status})"))
    }
}

/// Restaura la resolución del temporizador al valor previo.
pub fn reset_timer_resolution(prev: u32) -> bool {
    let mut current: u32 = 0;
    let status = unsafe { NtSetTimerResolution(prev, 0, &mut current) };
    status >= 0
}

/// Devuelve la resolución actual del temporizador (sin cambiarla).
pub fn query_timer_resolution() -> Option<u32> {
    let mut current: u32 = 0;
    let status = unsafe { NtSetTimerResolution(0, 0, &mut current) };
    if status >= 0 {
        Some(current)
    } else {
        None
    }
}

/// Estructura `OPENFILENAMEW` para `GetOpenFileNameW`.
#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: *mut std::ffi::c_void,
    hinstance: *mut std::ffi::c_void,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: *mut std::ffi::c_void,
    lpfn_hook: *mut std::ffi::c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut std::ffi::c_void,
    dw_reserved_context: u32,
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
const OFN_HIDEREADONLY: u32 = 0x0000_0004;

/// Abre un cuadro de diálogo para seleccionar un ejecutable.
/// Devuelve la ruta elegida o `None` si el usuario canceló.
pub fn pick_exe_file(hwnd: isize, initial_dir: Option<&str>) -> Option<String> {
    const MAX: usize = 4096;
    let mut file_buf = [0u16; MAX];

    let filter_wide = wide("Ejecutables (*.exe)\0*.exe\0Todos los archivos (*.*)\0*.*\0");
    let title_wide = wide("Seleccionar ejecutable del juego");

    let initial = initial_dir.map(|d| wide(d));
    let initial_ptr = initial
        .as_ref()
        .map(|v| v.as_ptr())
        .unwrap_or(std::ptr::null());

    let lpstr_title = title_wide.as_ptr();
    let def_ext_wide = wide("exe");
    let lpstr_def_ext = def_ext_wide.as_ptr();

    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: hwnd as *mut std::ffi::c_void,
        hinstance: std::ptr::null_mut(),
        lpstr_filter: filter_wide.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: MAX as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: initial_ptr,
        lpstr_title,
        flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext,
        l_cust_data: std::ptr::null_mut(),
        lpfn_hook: std::ptr::null_mut(),
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved_context: 0,
    };

    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        let s = String::from_utf16_lossy(&file_buf);
        let end = s.find('\0').unwrap_or(s.len());
        let s = &s[..end];
        if !s.is_empty() {
            return Some(s.to_string());
        }
    }
    None
}
