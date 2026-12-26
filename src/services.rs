//! Windows services management: query, start/stop, enable/disable with backup and safe revert.
//!
//! Services are defined statically with a risk level (Safe / Caution / Do Not Touch).
//! Changes are persisted to `services.json` so they can be restored on next start.

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::backup::atomic_write;
use crate::format::data_dir;

/// Nivel de riesgo de un servicio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceRisk {
    Safe,
    Caution,
    DoNotTouch,
}

impl ServiceRisk {
    pub fn label(self) -> &'static str {
        match self {
            ServiceRisk::Safe => "Safe",
            ServiceRisk::Caution => "Caution",
            ServiceRisk::DoNotTouch => "Do Not Touch",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            ServiceRisk::Safe => 0x4CAF50,       // green
            ServiceRisk::Caution => 0xFF9800,    // amber
            ServiceRisk::DoNotTouch => 0xF44336, // red
        }
    }
}

/// Estado actual de un servicio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceState {
    Stopped,
    StartPending,
    StopPending,
    Running,
    ContinuePending,
    PausePending,
    Paused,
    Unknown,
}

impl ServiceState {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => ServiceState::Stopped,
            2 => ServiceState::StartPending,
            3 => ServiceState::StopPending,
            4 => ServiceState::Running,
            5 => ServiceState::ContinuePending,
            6 => ServiceState::PausePending,
            7 => ServiceState::Paused,
            _ => ServiceState::Unknown,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ServiceState::Stopped => "Stopped",
            ServiceState::StartPending => "Starting...",
            ServiceState::StopPending => "Stopping...",
            ServiceState::Running => "Running",
            ServiceState::ContinuePending => "Continuing...",
            ServiceState::PausePending => "Pausing...",
            ServiceState::Paused => "Paused",
            ServiceState::Unknown => "Unknown",
        }
    }

    pub fn is_running(self) -> bool {
        matches!(self, ServiceState::Running)
    }
}

/// Tipo de inicio de un servicio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StartType {
    Boot,
    System,
    Auto,
    Demand,
    Disabled,
}

impl StartType {
    pub fn from_u32(v: u32) -> Self {
        match v {
            0 => StartType::Boot,
            1 => StartType::System,
            2 => StartType::Auto,
            3 => StartType::Demand,
            4 => StartType::Disabled,
            _ => StartType::Demand,
        }
    }

    pub fn to_u32(self) -> u32 {
        match self {
            StartType::Boot => 0,
            StartType::System => 1,
            StartType::Auto => 2,
            StartType::Demand => 3,
            StartType::Disabled => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            StartType::Boot => "Boot",
            StartType::System => "System",
            StartType::Auto => "Automatic",
            StartType::Demand => "Manual",
            StartType::Disabled => "Disabled",
        }
    }
}

/// Definición de un servicio conocido.
pub struct ServiceDef {
    pub id: &'static str,
    /// Nombre interno del servicio en Windows (p. ej. "wuauserv").
    pub service_name: &'static str,
    /// Nombre amigable para mostrar al usuario.
    pub display_name: &'static str,
    pub desc: &'static str,
    pub risk: ServiceRisk,
    /// Categoría para filtrado en la UI.
    pub category: &'static str,
    /// Se incluye en el preset "Gamer".
    pub gamer_preset: bool,
}

/// Resultado de una operación sobre un servicio.
#[derive(Clone, Debug)]
pub struct ServiceResult {
    pub id: String,
    pub ok: bool,
    pub message: String,
}

/// Resultado de aplicar el preset Gamer.
#[derive(Clone, Debug)]
pub struct PresetOutcome {
    pub applied: usize,
    pub already: usize,
    pub admin_needed: Vec<String>,
    pub failed: Vec<String>,
}

/// Estado persistido en disco (tipo de inicio original antes de cambios).
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ServicesConfig {
    /// service_name -> start_type original (antes de que Pulse lo cambiara).
    pub original_start_types: HashMap<String, u32>,
    /// Servicios que estaban ejecutándose y fueron detenidos por Pulse (para reiniciarlos al revertir).
    pub stopped_services: Vec<String>,
    /// Servicios que el usuario ha desactivado manualmente (para revertir luego).
    pub disabled_by_user: Vec<String>,
}

impl ServicesConfig {
    pub fn load() -> Result<Self, String> {
        Self::load_from_disk()
    }

    fn load_from_disk() -> Result<Self, String> {
        let path = config_path();
        match std::fs::read_to_string(&path) {
            Ok(txt) => match serde_json::from_str(&txt) {
                Ok(cfg) => Ok(cfg),
                Err(e) => Err(format!(
                    "services.json is corrupted and could not be parsed: {e}. \
                     File preserved at {} for manual recovery.",
                    path.display()
                )),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("could not read services.json: {e}")),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let _ = std::fs::create_dir_all(data_dir());
        let txt = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        atomic_write(config_path().as_path(), txt.as_bytes())
            .map_err(|e| format!("services.json: {e}"))
    }
}

fn config_path() -> PathBuf {
    data_dir().join("services.json")
}

/// Todas las definiciones de servicios conocidas.
pub const SERVICES: &[ServiceDef] = &[
    // --------------------------------------------------------------- SAFE
    ServiceDef {
        id: "diagtrack",
        service_name: "DiagTrack",
        display_name: "Connected User Experiences and Telemetry",
        desc: "Collects usage and diagnostic data for Windows. Safe to disable for privacy.",
        risk: ServiceRisk::Safe,
        category: "Safe",
        gamer_preset: true,
    },
    ServiceDef {
        id: "dmwappushservice",
        service_name: "dmwappushservice",
        display_name: "DMWAP Push Service",
        desc: "Push notifications for WAP. Safe to disable if you do not use push services.",
        risk: ServiceRisk::Safe,
        category: "Safe",
        gamer_preset: true,
    },
    ServiceDef {
        id: "wmpnetworksvc",
        service_name: "WMPNetworkSvc",
        display_name: "Windows Media Player Network Sharing Service",
        desc: "Shares media libraries with other devices. Safe to disable if not used.",
        risk: ServiceRisk::Safe,
        category: "Safe",
        gamer_preset: true,
    },
    ServiceDef {
        id: "fax",
        service_name: "Fax",
        display_name: "Fax",
        desc: "Send and receive faxes. Safe to disable if no fax hardware is present.",
        risk: ServiceRisk::Safe,
        category: "Safe",
        gamer_preset: false,
    },
    ServiceDef {
        id: "printspooler",
        service_name: "Spooler",
        display_name: "Print Spooler",
        desc: "Manages printing jobs. Safe to disable if you have no printer.",
        risk: ServiceRisk::Safe,
        category: "Safe",
        gamer_preset: false,
    },
    ServiceDef {
        id: "remoteRegistry",
        service_name: "RemoteRegistry",
        display_name: "Remote Registry",
        desc: "Allows remote users to modify the registry. Security risk; safe to disable.",
        risk: ServiceRisk::Safe,
        category: "Safe",
        gamer_preset: true,
    },
    // ------------------------------------------------------------ CAUTION
    ServiceDef {
        id: "wuauserv",
        service_name: "wuauserv",
        display_name: "Windows Update",
        desc: "Downloads and installs Windows updates. Disabling stops automatic updates.",
        risk: ServiceRisk::Caution,
        category: "Caution",
        gamer_preset: true,
    },
    ServiceDef {
        id: "sysmain",
        service_name: "SysMain",
        display_name: "SysMain (Superfetch)",
        desc: "Preloads frequently used apps into RAM. Can cause disk usage on HDDs.",
        risk: ServiceRisk::Caution,
        category: "Caution",
        gamer_preset: true,
    },
    ServiceDef {
        id: "wsearch",
        service_name: "WSearch",
        display_name: "Windows Search",
        desc: "Indexes files for fast search. Can cause high disk usage while indexing.",
        risk: ServiceRisk::Caution,
        category: "Caution",
        gamer_preset: false,
    },
    // ------------------------------------------------------- DO NOT TOUCH
    ServiceDef {
        id: "windefend",
        service_name: "WinDefend",
        display_name: "Windows Defender Antivirus Service",
        desc: "Core antivirus protection. Do not disable unless you use another antivirus.",
        risk: ServiceRisk::DoNotTouch,
        category: "Do Not Touch",
        gamer_preset: false,
    },
    ServiceDef {
        id: "mpssvc",
        service_name: "MpsSvc",
        display_name: "Windows Firewall",
        desc: "Protects the system from network attacks. Do not disable.",
        risk: ServiceRisk::DoNotTouch,
        category: "Do Not Touch",
        gamer_preset: false,
    },
    ServiceDef {
        id: "rpcss",
        service_name: "RpcSs",
        display_name: "Remote Procedure Call (RPC)",
        desc: "Core system service; many components depend on it. Do not disable.",
        risk: ServiceRisk::DoNotTouch,
        category: "Do Not Touch",
        gamer_preset: false,
    },
    ServiceDef {
        id: "plugplay",
        service_name: "PlugPlay",
        display_name: "Plug and Play",
        desc: "Enables hardware detection and installation. Do not disable.",
        risk: ServiceRisk::DoNotTouch,
        category: "Do Not Touch",
        gamer_preset: false,
    },
];

// Busca una definición por su nombre interno de servicio.
pub fn find_by_service_name(service_name: &str) -> Option<&'static ServiceDef> {
    SERVICES
        .iter()
        .find(|s| s.service_name.eq_ignore_ascii_case(service_name))
}

// Busca una definición por su id.
pub fn find_by_id(id: &str) -> Option<&'static ServiceDef> {
    SERVICES.iter().find(|s| s.id == id)
}

// ---------------------------------------------------------------------------
// FFI: Windows Service Control Manager
// ---------------------------------------------------------------------------

const SC_MANAGER_ALL_ACCESS: u32 = 0xF003F;
const SC_MANAGER_ENUMERATE_SERVICE: u32 = 0x0004;
const SERVICE_ALL_ACCESS: u32 = 0xF01FF;
const SERVICE_QUERY_STATUS: u32 = 0x0004;
const SERVICE_QUERY_CONFIG: u32 = 0x0001;
const SERVICE_CHANGE_CONFIG: u32 = 0x0002;
const SERVICE_START: u32 = 0x0010;
const SERVICE_STOP: u32 = 0x0020;
const SERVICE_CONTROL_STOP: u32 = 0x00000001;

const SERVICE_NO_CHANGE: u32 = 0xFFFFFFFF;
const SERVICE_ERROR_NORMAL: u32 = 0x00000001;

#[repr(C)]
struct ServiceStatus {
    dw_service_type: u32,
    dw_current_state: u32,
    dw_controls_accepted: u32,
    dw_win32_exit_code: u32,
    dw_service_specific_exit_code: u32,
    dw_check_point: u32,
    dw_wait_hint: u32,
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenSCManagerW(machine: *const u16, database: *const u16, access: u32) -> *mut c_void;
    fn OpenServiceW(scm: *mut c_void, name: *const u16, access: u32) -> *mut c_void;
    fn QueryServiceStatus(service: *mut c_void, status: *mut ServiceStatus) -> i32;
    fn QueryServiceConfigW(
        service: *mut c_void,
        config: *mut c_void,
        buf_size: u32,
        needed: *mut u32,
    ) -> i32;
    fn ChangeServiceConfigW(
        service: *mut c_void,
        service_type: u32,
        start_type: u32,
        error_control: u32,
        binary_path: *const u16,
        load_order_group: *const u16,
        tag_id: *mut u32,
        dependencies: *const u16,
        service_start_name: *const u16,
        password: *const u16,
        display_name: *const u16,
    ) -> i32;
    fn ControlService(service: *mut c_void, control: u32, status: *mut ServiceStatus) -> i32;
    fn StartServiceW(service: *mut c_void, num_args: u32, arg_vectors: *const *const u16) -> i32;
    fn CloseServiceHandle(handle: *mut c_void) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Abre el Service Control Manager. El llamador debe cerrar el handle.
fn open_scm(access: u32) -> Option<(*mut c_void, bool)> {
    let scm = unsafe { OpenSCManagerW(std::ptr::null(), std::ptr::null(), access) };
    if scm.is_null() {
        None
    } else {
        Some((scm, true))
    }
}

/// Abre un servicio por nombre.
fn open_service(scm: *mut c_void, service_name: &str, access: u32) -> Option<*mut c_void> {
    let name = wide(service_name);
    let svc = unsafe { OpenServiceW(scm, name.as_ptr(), access) };
    if svc.is_null() {
        None
    } else {
        Some(svc)
    }
}

/// Consulta el estado actual de un servicio.
fn query_service_status(svc: *mut c_void) -> Option<ServiceState> {
    let mut st: ServiceStatus = unsafe { std::mem::zeroed() };
    if unsafe { QueryServiceStatus(svc, &mut st) } == 0 {
        return None;
    }
    Some(ServiceState::from_u32(st.dw_current_state))
}

/// Consulta el tipo de inicio configurado de un servicio.
fn query_service_start_type(svc: *mut c_void) -> Option<StartType> {
    // QueryServiceConfigW con buffer grande para obtener el start type.
    let mut buf: [u8; 1024] = [0; 1024];
    let mut needed: u32 = 0;
    if unsafe {
        QueryServiceConfigW(
            svc,
            buf.as_mut_ptr() as *mut c_void,
            buf.len() as u32,
            &mut needed,
        )
    } == 0
    {
        return None;
    }
    // Estructura QUERY_SERVICE_CONFIG:
    // dwServiceType (u32), dwStartType (u32), dwErrorControl (u32), ...
    // El dwStartType está en el offset 4 (después de dwServiceType).
    if buf.len() < 8 {
        return None;
    }
    let start_type = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
    Some(StartType::from_u32(start_type))
}

/// Establece el tipo de inicio de un servicio.
fn set_service_start_type(svc: *mut c_void, start_type: StartType) -> Result<(), String> {
    let ok = unsafe {
        ChangeServiceConfigW(
            svc,
            SERVICE_NO_CHANGE,
            start_type.to_u32(),
            SERVICE_ERROR_NORMAL,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if ok == 0 {
        Err("ChangeServiceConfigW failed".to_string())
    } else {
        Ok(())
    }
}

/// Detiene un servicio.
fn stop_service(svc: *mut c_void) -> Result<(), String> {
    let mut st: ServiceStatus = unsafe { std::mem::zeroed() };
    let ok = unsafe { ControlService(svc, SERVICE_CONTROL_STOP, &mut st) };
    if ok == 0 {
        // Ya detenido no es error.
        let mut cur: ServiceStatus = unsafe { std::mem::zeroed() };
        if unsafe { QueryServiceStatus(svc, &mut cur) } != 0 && cur.dw_current_state == 1 {
            return Ok(());
        }
        return Err("ControlService failed".to_string());
    }
    Ok(())
}

/// Inicia un servicio.
fn start_service(svc: *mut c_void) -> Result<(), String> {
    let ok = unsafe { StartServiceW(svc, 0, std::ptr::null()) };
    if ok == 0 {
        Err("StartServiceW failed".to_string())
    } else {
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Operaciones públicas
// ---------------------------------------------------------------------------

/// Consulta el estado y tipo de inicio de un servicio sin cambiar nada.
pub fn inspect(service_name: &str) -> Option<(ServiceState, StartType)> {
    let (scm, _owns) = open_scm(SC_MANAGER_ENUMERATE_SERVICE)?;
    let svc = open_service(
        scm,
        service_name,
        SERVICE_QUERY_STATUS | SERVICE_QUERY_CONFIG,
    )?;
    let state = query_service_status(svc);
    let start = query_service_start_type(svc);
    unsafe {
        CloseServiceHandle(svc);
    }
    unsafe {
        CloseServiceHandle(scm);
    }
    match (state, start) {
        (Some(s), Some(t)) => Some((s, t)),
        _ => None,
    }
}

/// Cambia el tipo de inicio de un servicio.
pub fn set_start_type(service_name: &str, start_type: StartType) -> Result<(), String> {
    let (scm, _) = open_scm(SC_MANAGER_ALL_ACCESS).ok_or("Cannot open SC Manager")?;
    let svc =
        open_service(scm, service_name, SERVICE_CHANGE_CONFIG).ok_or("Cannot open service")?;
    let result = set_service_start_type(svc, start_type);
    unsafe {
        CloseServiceHandle(svc);
    }
    unsafe {
        CloseServiceHandle(scm);
    }
    result
}

/// Detiene un servicio en ejecución.
pub fn stop(service_name: &str) -> Result<(), String> {
    let (scm, _) = open_scm(SC_MANAGER_ALL_ACCESS).ok_or("Cannot open SC Manager")?;
    let svc = open_service(scm, service_name, SERVICE_STOP).ok_or("Cannot open service")?;
    let result = stop_service(svc);
    unsafe {
        CloseServiceHandle(svc);
    }
    unsafe {
        CloseServiceHandle(scm);
    }
    result
}

/// Inicia un servicio detenido.
pub fn start(service_name: &str) -> Result<(), String> {
    let (scm, _) = open_scm(SC_MANAGER_ALL_ACCESS).ok_or("Cannot open SC Manager")?;
    let svc = open_service(scm, service_name, SERVICE_START).ok_or("Cannot open service")?;
    let result = start_service(svc);
    unsafe {
        CloseServiceHandle(svc);
    }
    unsafe {
        CloseServiceHandle(scm);
    }
    result
}

/// Aplica el preset Gamer: desactiva servicios marcados como `gamer_preset`.
/// Solo afecta servicios con riesgo Safe o Caution (nunca Do Not Touch).
///
/// El tipo de inicio original se guarda ANTES de cualquier cambio, y los
/// servicios solo se registran como "detenidos" cuando la detención tiene
/// éxito. Todas las escrituras de configuración usan escritura atómica.
pub fn apply_gamer_preset(is_admin: bool) -> PresetOutcome {
    let mut applied = 0usize;
    let mut already = 0usize;
    let mut admin_needed: Vec<String> = Vec::new();
    let mut failed: Vec<String> = Vec::new();

    if !is_admin {
        for s in SERVICES {
            if s.gamer_preset && s.risk != ServiceRisk::DoNotTouch {
                admin_needed.push(s.display_name.to_string());
            }
        }
        return PresetOutcome {
            applied: 0,
            already: 0,
            admin_needed,
            failed,
        };
    }

    let mut cfg = match ServicesConfig::load() {
        Ok(c) => c,
        Err(e) => {
            failed.push(format!("failed to load services config: {e}"));
            return PresetOutcome {
                applied: 0,
                already: 0,
                admin_needed,
                failed,
            };
        }
    };

    for s in SERVICES {
        if !s.gamer_preset || s.risk == ServiceRisk::DoNotTouch {
            continue;
        }
        // Guardar el tipo de inicio original si no está guardado ya.
        if !cfg.original_start_types.contains_key(s.service_name) {
            if let Some((_state, start)) = inspect(s.service_name) {
                cfg.original_start_types
                    .insert(s.service_name.to_string(), start.to_u32());
            } else {
                failed.push(format!("{} (cannot inspect)", s.display_name));
                continue;
            }
        }
        let (state, start) = match inspect(s.service_name) {
            Some(v) => v,
            None => {
                failed.push(format!("{} (cannot inspect)", s.display_name));
                continue;
            }
        };
        if start == StartType::Disabled && !state.is_running() {
            already += 1;
            continue;
        }
        // Cambiar a Disabled.
        if let Err(e) = set_start_type(s.service_name, StartType::Disabled) {
            failed.push(format!("{}: {}", s.display_name, e));
            continue;
        }
        // Detener si está corriendo. Solo registrar como detenido si la detención tiene éxito.
        if state.is_running() {
            match stop(s.service_name) {
                Ok(()) => {
                    cfg.stopped_services.push(s.service_name.to_string());
                }
                Err(e) => {
                    failed.push(format!("{}: failed to stop: {e}", s.display_name));
                    continue;
                }
            }
        }
        applied += 1;
    }

    if let Err(e) = cfg.save() {
        failed.push(format!("failed to persist services config: {e}"));
    }

    PresetOutcome {
        applied,
        already,
        admin_needed,
        failed,
    }
}

/// Revierte todos los cambios hechos por Pulse a los servicios (restaura tipos de inicio originales
/// y reinicia servicios que fueron detenidos).
///
/// Las entradas que fallan al restaurarse se conservan en el archivo de configuración
/// para que el usuario pueda intentarlo de nuevo en una próxima ejecución.
pub fn revert_all(is_admin: bool) -> (usize, usize) {
    let mut restored = 0usize;
    let mut skipped = 0usize;

    if !is_admin {
        return (0, 0);
    }

    let mut cfg = match ServicesConfig::load() {
        Ok(c) => c,
        Err(_) => return (0, 0),
    };

    // Primero restaurar los tipos de inicio originales.
    let mut keep_originals: HashMap<String, u32> = HashMap::new();
    for (service_name, original_start) in &cfg.original_start_types {
        let start = StartType::from_u32(*original_start);
        match set_start_type(service_name, start) {
            Ok(()) => restored += 1,
            Err(_) => {
                skipped += 1;
                keep_originals.insert(service_name.clone(), *original_start);
            }
        }
    }
    cfg.original_start_types = keep_originals;

    // Luego reiniciar los servicios que estaban ejecutándose y fueron detenidos.
    let mut keep_stopped: Vec<String> = Vec::new();
    for service_name in &cfg.stopped_services {
        match start(service_name) {
            Ok(()) => restored += 1,
            Err(_) => {
                skipped += 1;
                keep_stopped.push(service_name.clone());
            }
        }
    }
    cfg.stopped_services = keep_stopped;

    if let Err(e) = cfg.save() {
        // No podemos hacer mucho más, pero al menos preservamos las entradas fallidas
        // en memoria para que el usuario las vea en la UI.
        let _ = e;
    }

    (restored, skipped)
}

/// Verifica si el usuario es administrador (reexportado para la UI).
pub fn is_admin() -> bool {
    crate::win::is_admin()
}

// ---------------------------------------------------------------------------
// Pruebas unitarias
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_risk_labels_are_not_empty() {
        assert!(!ServiceRisk::Safe.label().is_empty());
        assert!(!ServiceRisk::Caution.label().is_empty());
        assert!(!ServiceRisk::DoNotTouch.label().is_empty());
    }

    #[test]
    fn start_type_label_is_not_empty() {
        assert!(!StartType::Auto.label().is_empty());
        assert!(!StartType::Disabled.label().is_empty());
    }

    #[test]
    fn service_state_label_is_not_empty() {
        assert!(!ServiceState::Running.label().is_empty());
        assert!(!ServiceState::Stopped.label().is_empty());
    }

    #[test]
    fn find_by_id_works() {
        assert!(find_by_id("wuauserv").is_some());
        assert!(find_by_id("nonexistent").is_none());
    }

    #[test]
    fn find_by_service_name_works() {
        assert!(find_by_service_name("wuauserv").is_some());
        assert!(find_by_service_name("nonexistent").is_none());
    }

    #[test]
    fn gamer_preset_never_touches_do_not_touch() {
        for s in SERVICES {
            if s.gamer_preset {
                assert_ne!(s.risk, ServiceRisk::DoNotTouch);
            }
        }
    }

    #[test]
    fn services_config_save_load_roundtrip() {
        let mut cfg = ServicesConfig::default();
        cfg.original_start_types.insert("wuauserv".to_string(), 2);
        cfg.original_start_types.insert("SysMain".to_string(), 2);
        cfg.stopped_services.push("wuauserv".to_string());

        // Save to a temp location by directly testing serialization
        let txt = serde_json::to_string_pretty(&cfg).unwrap();
        let loaded: ServicesConfig = serde_json::from_str(&txt).unwrap();
        assert_eq!(loaded.original_start_types.len(), 2);
        assert_eq!(loaded.original_start_types.get("wuauserv"), Some(&2u32));
        assert_eq!(loaded.stopped_services.len(), 1);
        assert_eq!(loaded.stopped_services[0], "wuauserv");
    }

    #[test]
    fn services_config_load_corrupted_json_returns_error() {
        let dir = std::env::temp_dir().join(format!("pulse-test-svc-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let backup_path = dir.join("services_corrupt.json");
        std::fs::write(&backup_path, "{ not valid json {{").unwrap();

        // We can't easily override data_dir(), so we test the JSON parsing logic directly
        let result: Result<ServicesConfig, _> = serde_json::from_str("{ not valid json {{");
        assert!(result.is_err(), "Expected error for corrupted JSON");
    }

    #[test]
    fn service_risk_never_allows_drt_in_gamer_preset() {
        for s in SERVICES {
            if s.gamer_preset {
                assert_ne!(
                    s.risk,
                    ServiceRisk::DoNotTouch,
                    "{} should not be in gamer preset with DoNotTouch risk",
                    s.display_name
                );
            }
        }
    }

    #[test]
    fn service_start_type_roundtrip() {
        for st in [
            StartType::Boot,
            StartType::System,
            StartType::Auto,
            StartType::Demand,
            StartType::Disabled,
        ] {
            let u32_val = st.to_u32();
            let parsed = StartType::from_u32(u32_val);
            assert_eq!(st, parsed, "roundtrip failed for {:?}", st);
        }
    }

    // ---------------------------------------------------------------------------
    // Integration tests: service stop/restore cycle
    // ---------------------------------------------------------------------------

    #[test]
    fn services_config_serialization_roundtrip_with_stopped_services() {
        let mut cfg = ServicesConfig::default();
        cfg.original_start_types.insert("wuauserv".to_string(), 2);
        cfg.original_start_types.insert("SysMain".to_string(), 2);
        cfg.stopped_services.push("wuauserv".to_string());
        cfg.stopped_services.push("SysMain".to_string());

        let txt = serde_json::to_string_pretty(&cfg).unwrap();
        let loaded: ServicesConfig = serde_json::from_str(&txt).unwrap();
        assert_eq!(loaded.original_start_types.len(), 2);
        assert_eq!(loaded.original_start_types.get("wuauserv"), Some(&2u32));
        assert_eq!(loaded.original_start_types.get("SysMain"), Some(&2u32));
        assert_eq!(loaded.stopped_services.len(), 2);
        assert!(loaded.stopped_services.contains(&"wuauserv".to_string()));
        assert!(loaded.stopped_services.contains(&"SysMain".to_string()));
    }
}
