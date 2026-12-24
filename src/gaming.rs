//! Modo Juego: perfiles por juego, boost con un clic / automático y restauración segura.
//!
//! El boost aplica cambios temporales (plan de energía, prioridad y afinidad del
//! proceso del juego, purga de memoria en espera, silenciado de notificaciones,
//! pausa de Windows Update y suspensión de apps de fondo). Todo queda registrado
//! en `boost_state.json` para poder restaurarlo al salir del juego, al cerrar la
//! aplicación o, si el cierre fue inesperado, en el siguiente arranque.

use std::collections::HashSet;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use winreg::enums::*;
use winreg::RegKey;

use crate::backup::atomic_write;
use crate::format::{data_dir, now_unix};
use crate::i18n::{current_language, Language};
use crate::monitor::ProcInfo;
use crate::power::{self, PowerKind};
use crate::win;

/// Traducción rápida EN/ES para textos propios de esta función.
pub fn t(en: &'static str, es: &'static str) -> &'static str {
    if current_language() == Language::Es {
        es
    } else {
        en
    }
}

fn default_true() -> bool {
    true
}

// ---------------------------------------------------------------------------
// Modelo de datos
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GameSource {
    Steam,
    Epic,
    #[default]
    Manual,
}

impl GameSource {
    pub fn label(self) -> &'static str {
        match self {
            GameSource::Steam => "Steam",
            GameSource::Epic => "Epic Games",
            GameSource::Manual => t("Manual", "Manual"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GamePriority {
    #[default]
    Normal,
    AboveNormal,
    High,
}

impl GamePriority {
    pub fn all() -> [GamePriority; 3] {
        [
            GamePriority::Normal,
            GamePriority::AboveNormal,
            GamePriority::High,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            GamePriority::Normal => t("Normal", "Normal"),
            GamePriority::AboveNormal => t("Above normal", "Por encima de lo normal"),
            GamePriority::High => t("High", "Alta"),
        }
    }

    fn win_class(self) -> u32 {
        match self {
            GamePriority::Normal => 0x20,        // NORMAL_PRIORITY_CLASS
            GamePriority::AboveNormal => 0x8000, // ABOVE_NORMAL_PRIORITY_CLASS
            GamePriority::High => 0x80,          // HIGH_PRIORITY_CLASS
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BoostPlan {
    #[default]
    High,
    Ultimate,
}

impl BoostPlan {
    pub fn all() -> [BoostPlan; 2] {
        [BoostPlan::High, BoostPlan::Ultimate]
    }

    pub fn kind(self) -> PowerKind {
        match self {
            BoostPlan::High => PowerKind::High,
            BoostPlan::Ultimate => PowerKind::Ultimate,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BoostPlan::High => "High Performance",
            BoostPlan::Ultimate => "Ultimate Performance",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameProfile {
    pub id: String,
    pub name: String,
    /// Nombre del ejecutable del proceso (p. ej. `GTA5.exe`).
    pub exe: String,
    #[serde(default)]
    pub exe_path: String,
    #[serde(default)]
    pub source: GameSource,
    /// URI o ruta para lanzar el juego.
    #[serde(default)]
    pub launch: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub priority: GamePriority,
    /// Núcleos lógicos permitidos (índices). `None` = todos.
    #[serde(default)]
    pub affinity: Option<Vec<usize>>,
    #[serde(default)]
    pub plan: BoostPlan,
}

impl GameProfile {
    fn detected(
        id: String,
        name: String,
        exe_path: &Path,
        source: GameSource,
        launch: Option<String>,
    ) -> Option<Self> {
        let exe = exe_path.file_name()?.to_string_lossy().to_string();
        Some(Self {
            id,
            name,
            exe,
            exe_path: exe_path.to_string_lossy().to_string(),
            source,
            launch,
            enabled: true,
            priority: GamePriority::Normal,
            affinity: None,
            plan: BoostPlan::High,
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BgApp {
    pub exe: String,
    pub enabled: bool,
}

/// Apps que se pueden suspender durante el boost (nombre del ejecutable, etiqueta, activa por defecto).
/// Los navegadores, Discord, Spotify, etc. quedan desactivados por defecto para no interrumpir
/// la comunicación por voz ni el alt-tab.
pub const BG_PRESETS: &[(&str, &str, bool)] = &[
    ("chrome.exe", "Google Chrome", false),
    ("msedge.exe", "Microsoft Edge", false),
    ("firefox.exe", "Mozilla Firefox", false),
    ("brave.exe", "Brave", false),
    ("opera.exe", "Opera", false),
    ("vivaldi.exe", "Vivaldi", false),
    ("onedrive.exe", "OneDrive", true),
    ("teams.exe", "Microsoft Teams", true),
    ("ms-teams.exe", "Microsoft Teams", true),
    ("slack.exe", "Slack", true),
    ("zoom.exe", "Zoom", true),
    ("dropbox.exe", "Dropbox", true),
    ("googledrivefs.exe", "Google Drive", true),
    ("qbittorrent.exe", "qBittorrent", true),
    ("utorrent.exe", "µTorrent", true),
    ("thunderbird.exe", "Thunderbird", true),
    ("telegram.exe", "Telegram", false),
    ("discord.exe", "Discord", false),
    ("spotify.exe", "Spotify", false),
    ("whatsapp.exe", "WhatsApp", false),
];

pub fn bg_label(exe: &str) -> String {
    BG_PRESETS
        .iter()
        .find(|(e, _, _)| e.eq_ignore_ascii_case(exe))
        .map(|(_, label, _)| (*label).to_string())
        .unwrap_or_else(|| exe.to_string())
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct LastSession {
    pub game: String,
    pub duration_secs: u64,
    pub ended_unix: u64,
    pub actions: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GamingConfig {
    #[serde(default = "default_true")]
    pub auto_boost: bool,
    #[serde(default = "default_true")]
    pub purge_standby: bool,
    #[serde(default = "default_true")]
    pub pause_updates: bool,
    #[serde(default = "default_true")]
    pub mute_notifications: bool,
    #[serde(default = "default_true")]
    pub suspend_bg: bool,
    #[serde(default = "default_true")]
    pub timer_resolution: bool,
    #[serde(default)]
    pub bg_apps: Vec<BgApp>,
    #[serde(default)]
    pub games: Vec<GameProfile>,
    /// Juegos detectados que el usuario quitó de la lista.
    #[serde(default)]
    pub ignored: Vec<String>,
    #[serde(default)]
    pub last_session: Option<LastSession>,
}

impl Default for GamingConfig {
    fn default() -> Self {
        Self {
            auto_boost: true,
            purge_standby: true,
            pause_updates: true,
            mute_notifications: true,
            suspend_bg: true,
            timer_resolution: true,
            bg_apps: Vec::new(),
            games: Vec::new(),
            ignored: Vec::new(),
            last_session: None,
        }
    }
}

impl GamingConfig {
    /// Añade las apps predefinidas que falten (por si el archivo es antiguo).
    pub fn ensure_presets(&mut self) {
        for (exe, _, enabled) in BG_PRESETS {
            if !self.bg_apps.iter().any(|a| a.exe.eq_ignore_ascii_case(exe)) {
                self.bg_apps.push(BgApp {
                    exe: (*exe).to_string(),
                    enabled: *enabled,
                });
            }
        }
    }
}

/// Estado persistido en disco mientras el boost está activo (recuperación ante cierres).
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
struct BoostPersist {
    #[serde(default)]
    prev_plan_guid: Option<String>,
    #[serde(default)]
    toast_changed: bool,
    #[serde(default)]
    toast_prev: Option<u32>,
    #[serde(default)]
    wu_stopped: bool,
    #[serde(default)]
    timer_changed: bool,
    #[serde(default)]
    timer_prev: Option<u32>,
    #[serde(default)]
    suspended: Vec<(u32, String)>,
    #[serde(default)]
    game_pid: Option<u32>,
    #[serde(default)]
    game_exe: Option<String>,
    #[serde(default)]
    prev_priority: Option<u32>,
    #[serde(default)]
    prev_affinity: Option<usize>,
    #[serde(default)]
    priority_changed: bool,
    #[serde(default)]
    affinity_changed: bool,
}

/// Resultado de una acción del boost (para mostrar en la interfaz).
#[derive(Clone, Debug)]
pub struct ActionNote {
    pub label: String,
    pub ok: bool,
}

fn note(label: impl Into<String>, ok: bool) -> ActionNote {
    ActionNote {
        label: label.into(),
        ok,
    }
}

fn config_path() -> PathBuf {
    data_dir().join("gaming.json")
}

fn persist_path() -> PathBuf {
    data_dir().join("boost_state.json")
}

pub fn load_config() -> Result<GamingConfig, String> {
    match std::fs::read_to_string(config_path()) {
        Ok(txt) => match serde_json::from_str::<GamingConfig>(&txt) {
            Ok(cfg) => Ok(cfg),
            Err(e) => {
                // Do not silently replace a corrupted gaming.json. Preserve it
                // and report the error so the user can recover manually.
                Err(format!(
                    "gaming.json is corrupted and could not be parsed: {e}. \
                     File preserved at {} for manual recovery.",
                    config_path().display()
                ))
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // File doesn't exist yet - return default, no error.
            Ok(GamingConfig::default())
        }
        Err(e) => Err(format!("could not read gaming.json: {e}")),
    }
}

pub fn save_config(cfg: &GamingConfig) -> Result<(), String> {
    let txt = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    atomic_write(config_path().as_path(), txt.as_bytes()).map_err(|e| format!("gaming.json: {e}"))
}

fn save_persist(p: &BoostPersist) -> Result<(), String> {
    let txt = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    atomic_write(persist_path().as_path(), txt.as_bytes())
        .map_err(|e| format!("boost_state.json: {e}"))
}

// ---------------------------------------------------------------------------
// Estado en memoria
// ---------------------------------------------------------------------------

pub struct Gaming {
    pub cfg: GamingConfig,
    pub active: bool,
    /// Id del perfil que originó el boost (None = boost manual).
    pub source: Option<String>,
    pub game_name: Option<String>,
    pub game_exe: Option<String>,
    pub game_pid: Option<u32>,
    pub started: Option<Instant>,
    pub notes: Vec<ActionNote>,
    /// Perfil lanzado desde Pulse; se aplica el boost en cuanto aparezca el proceso.
    pub armed: Option<String>,
    pub armed_at: Option<Instant>,
    /// Se restauró un boost interrumpido al arrancar.
    pub recovered: bool,
    /// Juego abierto en el modal de configuración.
    pub modal_game: Option<String>,
    persist: BoostPersist,
}

impl Gaming {
    /// Loads gaming configuration from disk.
    ///
    /// If gaming.json is corrupted, preserves the file and logs an error,
    /// then falls back to default config. Does NOT silently replace it.
    pub fn load() -> Self {
        let recovered = recover_stale();
        let cfg = match load_config() {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Warning: {e}");
                GamingConfig::default()
            }
        };
        Self {
            cfg,
            active: false,
            source: None,
            game_name: None,
            game_exe: None,
            game_pid: None,
            started: None,
            notes: Vec::new(),
            armed: None,
            armed_at: None,
            recovered,
            modal_game: None,
            persist: BoostPersist::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        save_config(&self.cfg)
    }

    /// Returns true if a stale boost was recovered on this load, and resets the flag
    /// so the UI can show a one-time notification.
    pub fn take_recovered(&mut self) -> bool {
        let was_recovered = self.recovered;
        self.recovered = false;
        was_recovered
    }

    // ---- Gestión de juegos -------------------------------------------------

    pub fn toggle_game(&mut self, id: &str) -> Option<bool> {
        let g = self.cfg.games.iter_mut().find(|g| g.id == id)?;
        g.enabled = !g.enabled;
        let enabled = g.enabled;
        self.save();
        Some(enabled)
    }

    pub fn remove_game(&mut self, id: &str) -> Option<String> {
        let idx = self.cfg.games.iter().position(|g| g.id == id)?;
        let removed = self.cfg.games.remove(idx);
        if removed.source != GameSource::Manual {
            self.cfg.ignored.push(removed.id.clone());
        }
        if self.armed.as_deref() == Some(id) {
            self.armed = None;
        }
        self.save();
        Some(removed.name)
    }

    /// Añade un juego manual a partir de un `.exe`. Devuelve el nombre o un error legible.
    pub fn add_manual(&mut self, path: &Path) -> Result<String, String> {
        if !path.is_file() {
            return Err(t("The file does not exist.", "El archivo no existe.").to_string());
        }
        let exe = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if !exe.to_ascii_lowercase().ends_with(".exe") {
            return Err(t(
                "Only .exe files are supported.",
                "Solo se admiten archivos .exe.",
            )
            .to_string());
        }
        if self
            .cfg
            .games
            .iter()
            .any(|g| g.exe.eq_ignore_ascii_case(&exe))
        {
            return Err(format!(
                "{} ({})",
                t(
                    "That executable is already in the list",
                    "Ese ejecutable ya está en la lista"
                ),
                exe
            ));
        }
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| exe.clone());
        let name = stem.replace(['_', '-'], " ");
        let id = format!("exe:{}", exe.to_ascii_lowercase());
        let profile = GameProfile {
            id,
            name: name.clone(),
            exe,
            exe_path: path.to_string_lossy().to_string(),
            source: GameSource::Manual,
            launch: Some(path.to_string_lossy().to_string()),
            enabled: true,
            priority: GamePriority::Normal,
            affinity: None,
            plan: BoostPlan::High,
        };
        self.cfg.games.push(profile);
        self.save();
        Ok(name)
    }

    /// Reescanea Steam/Epic y añade juegos nuevos o actualiza rutas. Devuelve cuántos añadió.
    pub fn rescan(&mut self) -> usize {
        let before = self.cfg.games.len();
        if merge_discovered(&mut self.cfg) {
            self.save();
        }
        self.cfg.games.len().saturating_sub(before)
    }

    /// Vuelve a incluir los juegos detectados que el usuario había quitado.
    pub fn restore_removed(&mut self) {
        self.cfg.ignored.clear();
        let _ = merge_discovered(&mut self.cfg);
        self.save();
    }

    // ---- Boost -------------------------------------------------------------

    /// Aplica el boost. `profile`/`game_pid` son `None` en el boost manual.
    ///
    /// The recovery state is persisted to disk BEFORE any system changes are
    /// applied. If persistence fails, the boost is aborted entirely. If any
    /// boost action fails, previously applied changes are rolled back.
    pub fn begin_boost(
        &mut self,
        profile: Option<GameProfile>,
        game_pid: Option<u32>,
        is_admin: bool,
        processes: &[ProcInfo],
        self_pid: u32,
    ) -> Result<Vec<ActionNote>, String> {
        let mut notes: Vec<ActionNote> = Vec::new();
        let mut pers = BoostPersist {
            game_pid,
            game_exe: profile.as_ref().map(|g| g.exe.clone()),
            ..Default::default()
        };

        // -----------------------------------------------------------------
        // STEP 1: Persist recovery state BEFORE applying any system changes.
        // If we can't save the recovery state, we abort entirely - no changes
        // are made to the system. This guarantees crash-safe restore.
        // -----------------------------------------------------------------
        pers.prev_plan_guid = power::active_guid();
        save_persist(&pers).map_err(|e| {
            format!("Failed to persist boost recovery state before applying changes: {e}")
        })?;

        // Track what was successfully applied so we can roll back on failure.
        let mut plan_applied = false;
        let mut priority_applied = false;
        let mut affinity_applied = false;
        let mut standby_purged = false;
        let mut notifications_muted = false;
        let mut wu_paused = false;
        let mut timer_changed = false;
        let mut suspended_pids: Vec<u32> = Vec::new();

        // -----------------------------------------------------------------
        // STEP 2: Apply boost actions with rollback on failure.
        // -----------------------------------------------------------------

        // 2a) Plan de energía.
        let want = profile
            .as_ref()
            .map(|g| g.plan.kind())
            .unwrap_or(PowerKind::High);
        let mut applied_kind = want;
        match power::set_power_plan(want) {
            Ok(()) => {
                plan_applied = true;
                notes.push(note(
                    format!(
                        "{}: {}",
                        t("Power plan", "Plan de energía"),
                        applied_kind.label()
                    ),
                    true,
                ));
            }
            Err(e) => {
                if want == PowerKind::Ultimate {
                    match power::set_power_plan(PowerKind::High) {
                        Ok(()) => {
                            plan_applied = true;
                            applied_kind = PowerKind::High;
                            notes.push(note(
                                format!(
                                    "{}: {} (Ultimate unavailable, fell back to High)",
                                    t("Power plan", "Plan de energía"),
                                    applied_kind.label()
                                ),
                                true,
                            ));
                        }
                        Err(e2) => {
                            notes.push(note(
                                format!("{}: {}", t("Power plan", "Plan de energía"), e2),
                                false,
                            ));
                        }
                    }
                } else {
                    notes.push(note(
                        format!("{}: {}", t("Power plan", "Plan de energía"), e),
                        false,
                    ));
                }
            }
        }

        // 2b) Prioridad y afinidad del proceso del juego.
        if let (Some(pid), Some(game)) = (game_pid, profile.as_ref()) {
            if game.priority != GamePriority::Normal {
                match set_priority(pid, game.priority.win_class()) {
                    Ok(prev) => {
                        pers.prev_priority = prev;
                        pers.priority_changed = true;
                        priority_applied = true;
                        notes.push(note(
                            format!("{}: {}", t("Priority", "Prioridad"), game.priority.label()),
                            true,
                        ));
                    }
                    Err(_) => notes.push(note(
                        format!(
                            "{}: {}",
                            t("Priority", "Prioridad"),
                            t(
                                "no access (protected process?)",
                                "sin acceso (¿proceso protegido?)"
                            )
                        ),
                        false,
                    )),
                }
            }
            if let Some(cores) = &game.affinity {
                if !cores.is_empty() {
                    match set_affinity(pid, cores) {
                        Ok(Some(prev)) => {
                            pers.prev_affinity = Some(prev);
                            pers.affinity_changed = true;
                            affinity_applied = true;
                            notes.push(note(
                                format!("CPU: {} {}", cores.len(), t("cores", "núcleos")),
                                true,
                            ));
                        }
                        Ok(None) => {}
                        Err(_) => notes.push(note(
                            format!(
                                "CPU: {}",
                                t("could not set affinity", "no se pudo asignar la afinidad")
                            ),
                            false,
                        )),
                    }
                }
            }
        }

        // 2c) Purga de la lista de espera (standby) de memoria.
        if self.cfg.purge_standby {
            if purge_standby_list() {
                standby_purged = true;
                notes.push(note(
                    t("Standby memory purged", "Memoria en espera liberada"),
                    true,
                ));
            } else {
                notes.push(note(
                    format!(
                        "{} ({})",
                        t("Standby memory not purged", "Memoria en espera no liberada"),
                        t("requires admin", "requiere admin")
                    ),
                    false,
                ));
            }
        }

        // 2d) Silenciar notificaciones.
        if self.cfg.mute_notifications {
            let prev = read_toast_enabled();
            if prev == Some(0) {
                notes.push(note(
                    t(
                        "Notifications already muted",
                        "Notificaciones ya estaban silenciadas",
                    ),
                    true,
                ));
            } else if write_toast_enabled(Some(0)) {
                pers.toast_changed = true;
                pers.toast_prev = prev;
                notifications_muted = true;
                notes.push(note(
                    t("Notifications muted", "Notificaciones silenciadas"),
                    true,
                ));
            } else {
                notes.push(note(
                    t(
                        "Could not mute notifications",
                        "No se pudieron silenciar las notificaciones",
                    ),
                    false,
                ));
            }
        }

        // 2e) Pausar Windows Update mientras dura la sesión.
        if self.cfg.pause_updates {
            if !is_admin {
                notes.push(note(
                    format!("Windows Update: {}", t("requires admin", "requiere admin")),
                    false,
                ));
            } else {
                match wu_state() {
                    Some(s) if s != WU_RUNNING => {
                        notes.push(note(
                            t(
                                "Windows Update already idle",
                                "Windows Update ya estaba inactivo",
                            ),
                            true,
                        ));
                    }
                    Some(_) => match wu_stop() {
                        Ok(()) => {
                            pers.wu_stopped = true;
                            wu_paused = true;
                            notes.push(note(
                                t("Windows Update paused", "Windows Update pausado"),
                                true,
                            ));
                        }
                        Err(e) => notes.push(note(format!("Windows Update: {e}"), false)),
                    },
                    None => notes.push(note(
                        format!(
                            "Windows Update: {}",
                            t("service unavailable", "servicio no disponible")
                        ),
                        false,
                    )),
                }
            }
        }

        // 2f) Resolución del temporizador a 0.5 ms.
        if self.cfg.timer_resolution {
            if let Some(prev) = win::query_timer_resolution() {
                pers.timer_prev = Some(prev);
                if win::set_timer_resolution(5000).is_ok() {
                    pers.timer_changed = true;
                    timer_changed = true;
                    notes.push(note(
                        t("Timer resolution 0.5 ms", "Temporizador a 0.5 ms"),
                        true,
                    ));
                } else {
                    notes.push(note(
                        format!(
                            "{}: {}",
                            t("Timer resolution", "Temporizador"),
                            t("could not set", "no se pudo cambiar")
                        ),
                        false,
                    ));
                }
            } else {
                notes.push(note(
                    format!(
                        "{}: {}",
                        t("Timer resolution", "Temporizador"),
                        t("unavailable", "no disponible")
                    ),
                    false,
                ));
            }
        }

        // 2g) Suspender apps de fondo seleccionadas.
        if self.cfg.suspend_bg {
            let targets: HashSet<String> = self
                .cfg
                .bg_apps
                .iter()
                .filter(|a| a.enabled)
                .map(|a| a.exe.to_ascii_lowercase())
                .collect();
            if !targets.is_empty() {
                let game_exe_low = profile.as_ref().map(|g| g.exe.to_ascii_lowercase());
                let mut count = 0usize;
                for pr in processes {
                    let low = pr.name.to_ascii_lowercase();
                    if pr.pid <= 4 || pr.pid == self_pid || Some(pr.pid) == game_pid {
                        continue;
                    }
                    if low == "pulse-optimizer.exe"
                        || low == "explorer.exe"
                        || low == "dwm.exe"
                        || win::is_protected_process(&low)
                    {
                        continue;
                    }
                    if game_exe_low.as_deref() == Some(low.as_str()) {
                        continue;
                    }
                    if !targets.contains(&low) || pers.suspended.iter().any(|(p, _)| *p == pr.pid) {
                        continue;
                    }
                    if suspend_process(pr.pid) {
                        pers.suspended.push((pr.pid, pr.name.clone()));
                        suspended_pids.push(pr.pid);
                        count += 1;
                    }
                }
                if count > 0 {
                    notes.push(note(
                        format!(
                            "{} {}",
                            count,
                            t("background apps suspended", "apps de fondo suspendidas")
                        ),
                        true,
                    ));
                }
            }
        }

        // -----------------------------------------------------------------
        // STEP 3: Persist the complete recovery state now that all actions
        // have been attempted. This ensures crash-safe restore.
        // -----------------------------------------------------------------
        save_persist(&pers).map_err(|e| {
            format!("Failed to persist boost recovery state after applying changes: {e}")
        })?;

        self.active = true;
        self.source = profile.as_ref().map(|g| g.id.clone());
        self.game_name = profile.as_ref().map(|g| g.name.clone());
        self.game_exe = profile.as_ref().map(|g| g.exe.clone());
        self.game_pid = game_pid;
        self.started = Some(Instant::now());
        self.notes = notes.clone();
        self.persist = pers;
        self.armed = None;
        self.armed_at = None;

        Ok(notes)
    }

    /// Finaliza el boost, restaura todo y devuelve el resumen si fue una sesión de juego.
    pub fn end_boost(&mut self) -> Option<LastSession> {
        if !self.active {
            return None;
        }
        let pers = std::mem::take(&mut self.persist);
        restore_persist(&pers);
        let _ = std::fs::remove_file(persist_path());

        let summary = self.game_name.as_ref().map(|name| LastSession {
            game: name.clone(),
            duration_secs: self.started.map(|s| s.elapsed().as_secs()).unwrap_or(0),
            ended_unix: now_unix(),
            actions: self.notes.iter().filter(|n| n.ok).count(),
        });
        if let Some(ls) = &summary {
            self.cfg.last_session = Some(ls.clone());
            self.save();
        }

        self.active = false;
        self.source = None;
        self.game_name = None;
        self.game_exe = None;
        self.game_pid = None;
        self.started = None;
        self.notes.clear();
        self.armed = None;
        self.armed_at = None;
        summary
    }
}

/// Busca el proceso de alguno de los juegos indicados. Devuelve el perfil y el PID.
pub fn detect_game_process(
    games: &[GameProfile],
    procs: &[ProcInfo],
) -> Option<(GameProfile, u32)> {
    let self_pid = std::process::id();
    let mut best: Option<(GameProfile, u32, u64)> = None;
    for g in games {
        let exe = g.exe.to_ascii_lowercase();
        if exe.is_empty() {
            continue;
        }
        for p in procs {
            if p.pid <= 4 || p.pid == self_pid {
                continue;
            }
            if p.name.to_ascii_lowercase() != exe {
                continue;
            }
            if best
                .as_ref()
                .map(|(_, _, mem)| p.mem > *mem)
                .unwrap_or(true)
            {
                best = Some((g.clone(), p.pid, p.mem));
            }
        }
    }
    best.map(|(g, pid, _)| (g, pid))
}

fn recover_stale() -> bool {
    let path = persist_path();
    let Ok(txt) = std::fs::read_to_string(&path) else {
        return false;
    };
    match serde_json::from_str::<BoostPersist>(&txt) {
        Ok(st) => {
            restore_persist(&st);
            let _ = std::fs::remove_file(&path);
            true
        }
        Err(_) => {
            // Corrupted boost state file - remove it to prevent repeated failures.
            let _ = std::fs::remove_file(&path);
            false
        }
    }
}

/// Deshace todos los cambios registrados en `st`.
fn restore_persist(st: &BoostPersist) {
    // Apps suspendidas: reanudar solo si el PID sigue siendo el mismo ejecutable.
    for (pid, name) in &st.suspended {
        if process_file_name(*pid)
            .map(|n| n.eq_ignore_ascii_case(name))
            .unwrap_or(false)
        {
            resume_process(*pid);
        }
    }
    // Prioridad / afinidad del proceso del juego (si sigue en ejecución).
    if (st.priority_changed || st.affinity_changed) && st.game_pid.is_some() {
        let pid = st.game_pid.unwrap_or(0);
        let same = match &st.game_exe {
            Some(exe) => process_file_name(pid)
                .map(|n| n.eq_ignore_ascii_case(exe))
                .unwrap_or(false),
            None => true,
        };
        if same {
            restore_process_tweaks(
                pid,
                st.prev_priority,
                st.prev_affinity,
                st.priority_changed,
                st.affinity_changed,
            );
        }
    }
    // Plan de energía original (puede ser un plan personalizado).
    if let Some(guid) = &st.prev_plan_guid {
        let _ = power::activate_guid(guid);
    }
    // Notificaciones.
    if st.toast_changed {
        write_toast_enabled(st.toast_prev);
    }
    // Resolución del temporizador.
    if st.timer_changed {
        if let Some(prev) = st.timer_prev {
            win::reset_timer_resolution(prev);
        }
    }
    // Windows Update.
    if st.wu_stopped {
        let _ = wu_start();
    }
}

// ---------------------------------------------------------------------------
// Descubrimiento de juegos (Steam, Epic Games, manual)
// ---------------------------------------------------------------------------

/// Fusiona los juegos detectados en la configuración sin pisar las preferencias
/// del usuario. Devuelve `true` si hubo cambios.
fn merge_discovered(cfg: &mut GamingConfig) -> bool {
    let mut changed = false;
    for g in discover_games() {
        if cfg.ignored.contains(&g.id) {
            continue;
        }
        if let Some(existing) = cfg.games.iter_mut().find(|x| x.id == g.id) {
            if existing.name != g.name
                || existing.exe != g.exe
                || existing.exe_path != g.exe_path
                || existing.launch != g.launch
            {
                existing.name = g.name;
                existing.exe = g.exe;
                existing.exe_path = g.exe_path;
                existing.launch = g.launch;
                changed = true;
            }
        } else if !cfg.games.iter().any(|x| x.exe.eq_ignore_ascii_case(&g.exe)) {
            cfg.games.push(g);
            changed = true;
        }
    }
    if changed {
        cfg.games
            .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    }
    changed
}

/// Juegos instalados detectados en Steam y Epic Games.
pub fn discover_games() -> Vec<GameProfile> {
    let mut out: Vec<GameProfile> = Vec::new();
    discover_steam(&mut out);
    discover_epic(&mut out);
    let mut seen: HashSet<String> = HashSet::new();
    out.retain(|g| seen.insert(g.exe.to_ascii_lowercase()));
    out
}

fn steam_root() -> Option<PathBuf> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = hkcu.open_subkey_with_flags("Software\\Valve\\Steam", KEY_READ) {
        if let Ok(p) = key.get_value::<String, _>("SteamPath") {
            let pb = PathBuf::from(p.replace('/', "\\"));
            if pb.is_dir() {
                return Some(pb);
            }
        }
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(key) = hklm.open_subkey_with_flags("SOFTWARE\\WOW6432Node\\Valve\\Steam", KEY_READ) {
        if let Ok(p) = key.get_value::<String, _>("InstallPath") {
            let pb = PathBuf::from(p);
            if pb.is_dir() {
                return Some(pb);
            }
        }
    }
    let def = PathBuf::from("C:\\Program Files (x86)\\Steam");
    def.is_dir().then_some(def)
}

/// Devuelve los pares entrecomillados de una línea VDF: `"clave" "valor"`.
fn vdf_tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    for ch in line.chars() {
        if ch == '"' {
            if in_q {
                out.push(std::mem::take(&mut cur));
            }
            in_q = !in_q;
        } else if in_q {
            cur.push(ch);
        }
    }
    out
}

fn vdf_unescape(s: &str) -> String {
    s.replace("\\\\", "\\")
}

/// Rutas de bibliotecas Steam declaradas en `libraryfolders.vdf`.
fn parse_library_paths(text: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for line in text.lines() {
        let toks = vdf_tokens(line);
        if toks.len() >= 2 && toks[0].eq_ignore_ascii_case("path") {
            let p = PathBuf::from(vdf_unescape(&toks[1]));
            if !out.iter().any(|x: &PathBuf| x == &p) {
                out.push(p);
            }
        }
    }
    out
}

/// Campos de un `appmanifest_*.acf`: (appid, name, installdir).
fn parse_appmanifest(text: &str) -> (String, String, String) {
    let (mut appid, mut name, mut dir) = (String::new(), String::new(), String::new());
    for line in text.lines() {
        let toks = vdf_tokens(line);
        if toks.len() < 2 {
            continue;
        }
        match toks[0].to_ascii_lowercase().as_str() {
            "appid" => appid = toks[1].trim().to_string(),
            "name" => name = toks[1].trim().to_string(),
            "installdir" => dir = toks[1].trim().to_string(),
            _ => {}
        }
    }
    (appid, name, dir)
}

fn is_tool_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    [
        "redistributable",
        "steamworks",
        "proton",
        "steam linux runtime",
        "steamvr",
        "soundtrack",
        "dedicated server",
        "steam sdk",
    ]
    .iter()
    .any(|w| n.contains(w))
}

fn discover_steam(out: &mut Vec<GameProfile>) {
    let Some(root) = steam_root() else {
        return;
    };
    let mut libraries: Vec<PathBuf> = vec![root.clone()];
    if let Ok(vdf) = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
        for p in parse_library_paths(&vdf) {
            if !libraries.iter().any(|x| x == &p) {
                libraries.push(p);
            }
        }
    }
    for lib in libraries {
        let apps = lib.join("steamapps");
        let Ok(rd) = std::fs::read_dir(&apps) else {
            continue;
        };
        for ent in rd.flatten() {
            let fname = ent.file_name().to_string_lossy().to_string();
            let low = fname.to_ascii_lowercase();
            if !low.starts_with("appmanifest_") || !low.ends_with(".acf") {
                continue;
            }
            let Ok(txt) = std::fs::read_to_string(ent.path()) else {
                continue;
            };
            let (appid, name, installdir) = parse_appmanifest(&txt);
            if appid.is_empty() || name.is_empty() || installdir.is_empty() || is_tool_name(&name) {
                continue;
            }
            let game_dir = apps.join("common").join(&installdir);
            if !game_dir.is_dir() {
                continue;
            }
            let Some(exe_path) = find_main_exe(&game_dir) else {
                continue;
            };
            let launch = format!("steam://rungameid/{appid}");
            if let Some(p) = GameProfile::detected(
                format!("steam:{appid}"),
                name,
                &exe_path,
                GameSource::Steam,
                Some(launch),
            ) {
                out.push(p);
            }
        }
    }
}

fn discover_epic(out: &mut Vec<GameProfile>) {
    let dir = crate::format::program_data()
        .join("Epic")
        .join("EpicGamesLauncher")
        .join("Data")
        .join("Manifests");
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return;
    };
    for ent in rd.flatten() {
        let path = ent.path();
        let is_item = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("item"))
            .unwrap_or(false);
        if !is_item {
            continue;
        }
        let Ok(txt) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) else {
            continue;
        };
        let field = |k: &str| -> String {
            v.get(k)
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim()
                .to_string()
        };
        let name = field("DisplayName");
        let loc = field("InstallLocation");
        let rel = field("LaunchExecutable");
        let app = field("AppName");
        if name.is_empty() || loc.is_empty() || rel.is_empty() || app.is_empty() {
            continue;
        }
        let exe_path = Path::new(&loc).join(rel.replace('/', "\\"));
        if !exe_path.is_file() {
            continue;
        }
        let ns = field("CatalogNamespace");
        let item = field("CatalogItemId");
        let launch = if !ns.is_empty() && !item.is_empty() {
            format!("com.epicgames.launcher://apps/{ns}%3A{item}%3A{app}?action=launch&silent=true")
        } else {
            format!("com.epicgames.launcher://apps/{app}?action=launch&silent=true")
        };
        if let Some(p) = GameProfile::detected(
            format!("epic:{app}"),
            name,
            &exe_path,
            GameSource::Epic,
            Some(launch),
        ) {
            out.push(p);
        }
    }
}

/// Busca el ejecutable principal dentro de la carpeta de un juego (el más grande
/// que no parezca un instalador, crash handler o launcher auxiliar).
fn find_main_exe(dir: &Path) -> Option<PathBuf> {
    const SKIP_DIRS: &[&str] = &[
        "redist",
        "_commonredist",
        "directx",
        "directx_managed",
        "dotnet",
        "support",
        "easyanticheat",
        "battleye",
        "installers",
        "installer",
        "vcredist",
        "__installer",
        "crashreportclient",
        "soundtrack",
        "artbook",
        "manual",
    ];
    const SKIP_PARTS: &[&str] = &[
        "unins",
        "vcredist",
        "dxsetup",
        "dxwebsetup",
        "dotnet",
        "oalinst",
        "crashreport",
        "crashhandler",
        "crashsender",
        "reporter",
        "ue4prereq",
        "ueprereq",
        "prereq",
        "easyanticheat",
        "start_protected_game",
        "beservice",
        "setup",
        "install",
        "helper",
        "update",
        "launcher",
        "touchup",
    ];
    fn walk(dir: &Path, depth: usize, out: &mut Vec<(PathBuf, u64, bool)>) {
        if depth > 4 {
            return;
        }
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let path = e.path();
            let Ok(ft) = e.file_type() else {
                continue;
            };
            if ft.is_dir() {
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                if SKIP_DIRS.contains(&name.as_str()) {
                    continue;
                }
                walk(&path, depth + 1, out);
            } else if ft.is_file() {
                let name = e.file_name().to_string_lossy().to_string();
                let low = name.to_ascii_lowercase();
                if !low.ends_with(".exe") {
                    continue;
                }
                let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                if size < 64 * 1024 {
                    continue;
                }
                let penalized = SKIP_PARTS.iter().any(|p| low.contains(p));
                out.push((path, size, penalized));
            }
        }
    }
    let mut exes: Vec<(PathBuf, u64, bool)> = Vec::new();
    walk(dir, 0, &mut exes);
    let good: Vec<&(PathBuf, u64, bool)> = exes.iter().filter(|(_, _, pen)| !*pen).collect();
    let pool: Vec<&(PathBuf, u64, bool)> = if good.is_empty() {
        exes.iter().collect()
    } else {
        good
    };
    pool.into_iter()
        .max_by_key(|(_, size, _)| *size)
        .map(|(p, _, _)| p.clone())
}

// ---------------------------------------------------------------------------
// FFI de Windows: procesos, servicios, memoria y notificaciones
// ---------------------------------------------------------------------------

const PROCESS_SET_INFORMATION: u32 = 0x0200;
const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
const PROCESS_SUSPEND_RESUME: u32 = 0x0800;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn SetPriorityClass(handle: *mut c_void, class: u32) -> i32;
    fn GetPriorityClass(handle: *mut c_void) -> u32;
    fn SetProcessAffinityMask(handle: *mut c_void, mask: usize) -> i32;
    fn GetProcessAffinityMask(
        handle: *mut c_void,
        process_mask: *mut usize,
        system_mask: *mut usize,
    ) -> i32;
    fn QueryFullProcessImageNameW(
        handle: *mut c_void,
        flags: u32,
        exe_name: *mut u16,
        size: *mut u32,
    ) -> i32;
}

#[link(name = "ntdll")]
extern "system" {
    fn NtSuspendProcess(handle: *mut c_void) -> i32;
    fn NtResumeProcess(handle: *mut c_void) -> i32;
    fn NtSetSystemInformation(class: u32, info: *mut c_void, len: u32) -> i32;
    fn RtlAdjustPrivilege(privilege: u32, enable: u8, current_thread: u8, old: *mut u8) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenSCManagerW(machine: *const u16, database: *const u16, access: u32) -> *mut c_void;
    fn OpenServiceW(scm: *mut c_void, name: *const u16, access: u32) -> *mut c_void;
    fn QueryServiceStatus(service: *mut c_void, status: *mut ServiceStatus) -> i32;
    fn ControlService(service: *mut c_void, control: u32, status: *mut ServiceStatus) -> i32;
    fn StartServiceW(service: *mut c_void, argc: u32, argv: *const *const u16) -> i32;
    fn CloseServiceHandle(handle: *mut c_void) -> i32;
}

struct Handle(*mut c_void);

impl Handle {
    fn open(pid: u32, access: u32) -> Option<Self> {
        if pid <= 4 {
            return None;
        }
        let h = unsafe { OpenProcess(access, 0, pid) };
        if h.is_null() {
            None
        } else {
            Some(Self(h))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

/// Cambia la clase de prioridad del proceso. Devuelve la clase anterior.
fn set_priority(pid: u32, class: u32) -> Result<Option<u32>, String> {
    let h = Handle::open(pid, PROCESS_SET_INFORMATION | PROCESS_QUERY_INFORMATION)
        .ok_or_else(|| "OpenProcess".to_string())?;
    let prev = unsafe { GetPriorityClass(h.0) };
    let ok = unsafe { SetPriorityClass(h.0, class) };
    if ok != 0 {
        Ok((prev != 0).then_some(prev))
    } else {
        Err("SetPriorityClass".to_string())
    }
}

/// Aplica una máscara de afinidad a partir de los índices de núcleo indicados.
/// Devuelve la máscara anterior, o `None` si no había nada que cambiar.
fn set_affinity(pid: u32, cores: &[usize]) -> Result<Option<usize>, String> {
    let h = Handle::open(pid, PROCESS_SET_INFORMATION | PROCESS_QUERY_INFORMATION)
        .ok_or_else(|| "OpenProcess".to_string())?;
    let (mut pmask, mut smask) = (0usize, 0usize);
    let ok = unsafe { GetProcessAffinityMask(h.0, &mut pmask, &mut smask) };
    if ok == 0 || smask == 0 {
        return Err("GetProcessAffinityMask".to_string());
    }
    let mut mask = 0usize;
    for &i in cores {
        if i < usize::BITS as usize && (smask & (1usize << i)) != 0 {
            mask |= 1usize << i;
        }
    }
    if mask == 0 || mask == smask || mask == pmask {
        return Ok(None);
    }
    let ok = unsafe { SetProcessAffinityMask(h.0, mask) };
    if ok != 0 {
        Ok(Some(pmask))
    } else {
        Err("SetProcessAffinityMask".to_string())
    }
}

fn restore_process_tweaks(
    pid: u32,
    prev_priority: Option<u32>,
    prev_affinity: Option<usize>,
    priority_changed: bool,
    affinity_changed: bool,
) {
    let access = PROCESS_SET_INFORMATION | PROCESS_QUERY_INFORMATION;
    let Some(h) = Handle::open(pid, access) else {
        return;
    };
    if affinity_changed {
        if let Some(mask) = prev_affinity {
            unsafe {
                SetProcessAffinityMask(h.0, mask);
            }
        }
    }
    if priority_changed {
        if let Some(class) = prev_priority {
            unsafe {
                SetPriorityClass(h.0, class);
            }
        }
    }
}

fn process_file_name(pid: u32) -> Option<String> {
    let h = Handle::open(pid, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let mut buf = [0u16; 520];
    let mut len = buf.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(h.0, 0, buf.as_mut_ptr(), &mut len) };
    if ok == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&buf[..len as usize]);
    Path::new(&path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
}

fn suspend_process(pid: u32) -> bool {
    match Handle::open(pid, PROCESS_SUSPEND_RESUME) {
        Some(h) => (unsafe { NtSuspendProcess(h.0) }) >= 0,
        None => false,
    }
}

fn resume_process(pid: u32) -> bool {
    match Handle::open(pid, PROCESS_SUSPEND_RESUME) {
        Some(h) => (unsafe { NtResumeProcess(h.0) }) >= 0,
        None => false,
    }
}

/// Purga la lista de espera (standby) de memoria. Requiere administrador.
fn purge_standby_list() -> bool {
    unsafe {
        let mut old: u8 = 0;
        RtlAdjustPrivilege(13, 1, 0, &mut old); // SeProfileSingleProcessPrivilege
        let command: u32 = 4; // MemoryPurgeStandbyList
        NtSetSystemInformation(80, &command as *const u32 as *mut c_void, 4) >= 0
    }
}

// ---- Servicio Windows Update (wuauserv) ----

#[repr(C)]
struct ServiceStatus {
    service_type: u32,
    current_state: u32,
    controls_accepted: u32,
    win32_exit_code: u32,
    service_specific_exit_code: u32,
    check_point: u32,
    wait_hint: u32,
}

const WU_RUNNING: u32 = 4;
const WU_STOPPED: u32 = 1;

fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Abre el servicio `wuauserv` con los permisos indicados.
fn open_wu(access: u32) -> Option<(Handle, Handle)> {
    let scm = unsafe { OpenSCManagerW(std::ptr::null(), std::ptr::null(), 0x0001) };
    if scm.is_null() {
        return None;
    }
    let scm = Handle(scm);
    let name = wide("wuauserv");
    let svc = unsafe { OpenServiceW(scm.0, name.as_ptr(), access) };
    if svc.is_null() {
        return None;
    }
    Some((scm, Handle(svc)))
}

/// Estado actual del servicio (1 = detenido, 4 = en ejecución…).
fn wu_state() -> Option<u32> {
    let (_scm, svc) = open_wu(0x0004)?; // SERVICE_QUERY_STATUS
    let mut st: ServiceStatus = unsafe { std::mem::zeroed() };
    if unsafe { QueryServiceStatus(svc.0, &mut st) } == 0 {
        return None;
    }
    Some(st.current_state)
}

fn wu_stop() -> Result<(), String> {
    let (_scm, svc) = open_wu(0x0004 | 0x0020).ok_or_else(|| "OpenService".to_string())?;
    let mut st: ServiceStatus = unsafe { std::mem::zeroed() };
    if unsafe { ControlService(svc.0, 1, &mut st) } == 0 {
        // Si ya estaba detenido, no es un error.
        if unsafe { QueryServiceStatus(svc.0, &mut st) } != 0 && st.current_state == WU_STOPPED {
            return Ok(());
        }
        return Err("ControlService".to_string());
    }
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(120));
        let mut cur: ServiceStatus = unsafe { std::mem::zeroed() };
        if unsafe { QueryServiceStatus(svc.0, &mut cur) } == 0 || cur.current_state == WU_STOPPED {
            break;
        }
    }
    Ok(())
}

fn wu_start() -> Result<(), String> {
    let (_scm, svc) = open_wu(0x0004 | 0x0010).ok_or_else(|| "OpenService".to_string())?;
    let mut st: ServiceStatus = unsafe { std::mem::zeroed() };
    if unsafe { QueryServiceStatus(svc.0, &mut st) } != 0 && st.current_state == WU_RUNNING {
        return Ok(());
    }
    if unsafe { StartServiceW(svc.0, 0, std::ptr::null()) } == 0 {
        let mut cur: ServiceStatus = unsafe { std::mem::zeroed() };
        if unsafe { QueryServiceStatus(svc.0, &mut cur) } == 0 || cur.current_state != WU_RUNNING {
            return Err("StartService".to_string());
        }
    }
    Ok(())
}

// ---- Notificaciones (HKCU) ----

const NOTIF_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\PushNotifications";

fn read_toast_enabled() -> Option<u32> {
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(NOTIF_KEY, KEY_READ)
        .ok()?;
    key.get_value::<u32, _>("ToastEnabled").ok()
}

/// Escribe `ToastEnabled`; con `None` elimina el valor (vuelve al comportamiento por defecto).
fn write_toast_enabled(value: Option<u32>) -> bool {
    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(NOTIF_KEY, KEY_READ | KEY_SET_VALUE)
    else {
        return false;
    };
    match value {
        Some(v) => key.set_value("ToastEnabled", &v).is_ok(),
        None => match key.delete_value("ToastEnabled") {
            Ok(()) => true,
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        },
    }
}

// ---------------------------------------------------------------------------
// Pruebas
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vdf_tokens_reads_quoted_pairs() {
        let toks = vdf_tokens("\t\"path\"\t\t\"D:\\\\SteamLibrary\"");
        assert_eq!(
            toks,
            vec!["path".to_string(), "D:\\\\SteamLibrary".to_string()]
        );
        assert_eq!(vdf_unescape(&toks[1]), "D:\\SteamLibrary");
    }

    #[test]
    fn library_paths_are_parsed() {
        let text = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}\n";
        let paths = parse_library_paths(text);
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[1], PathBuf::from("D:\\SteamLibrary"));
    }

    #[test]
    fn appmanifest_fields_are_parsed() {
        let text = "\"AppState\"\n{\n\t\"appid\"\t\t\"730\"\n\t\"name\"\t\t\"Counter-Strike 2\"\n\t\"installdir\"\t\t\"Counter-Strike Global Offensive\"\n}\n";
        let (appid, name, dir) = parse_appmanifest(text);
        assert_eq!(appid, "730");
        assert_eq!(name, "Counter-Strike 2");
        assert_eq!(dir, "Counter-Strike Global Offensive");
    }

    #[test]
    fn tool_names_are_filtered() {
        assert!(is_tool_name("Steamworks Common Redistributables"));
        assert!(is_tool_name("Proton 9.0"));
        assert!(!is_tool_name("PUBG: BATTLEGROUNDS"));
    }

    #[test]
    fn priority_classes_match_win32() {
        assert_eq!(GamePriority::Normal.win_class(), 0x20);
        assert_eq!(GamePriority::AboveNormal.win_class(), 0x8000);
        assert_eq!(GamePriority::High.win_class(), 0x80);
    }
}
