//! Windows power plans via `powercfg`.

use winreg::enums::*;
use winreg::RegKey;

use crate::backup::{read_sz, Hive};
use crate::win;

const POWER_SCHEMES_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerKind {
    Saver,
    Balanced,
    High,
    Ultimate,
}

impl PowerKind {
    pub fn label(self) -> &'static str {
        match self {
            PowerKind::Saver => "Power Saver",
            PowerKind::Balanced => "Balanced",
            PowerKind::High => "High Performance",
            PowerKind::Ultimate => "Ultimate Performance",
        }
    }

    pub fn guid(self) -> &'static str {
        match self {
            PowerKind::Saver => "a1841308-3541-4fab-bc81-f71556f20b4a",
            PowerKind::Balanced => "381b4222-f694-41f0-9685-ff5bb260df2e",
            PowerKind::High => "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c",
            PowerKind::Ultimate => "e9a42b02-d5df-448d-aa00-03f14749eb61",
        }
    }
}

const ALL_KINDS: [PowerKind; 4] = [
    PowerKind::Saver,
    PowerKind::Balanced,
    PowerKind::High,
    PowerKind::Ultimate,
];

#[link(name = "shlwapi")]
extern "system" {
    fn SHLoadIndirectString(
        psz_source: *const u16,
        psz_out_buf: *mut u16,
        cch_out_buf: u32,
        ppv_reserved: *mut *mut core::ffi::c_void,
    ) -> i32;
}

/// Resolves an indirect Registry string (`@C:\Windows\...\powrprof.dll,-15`)
/// to the localized power plan name.
fn resolve_indirect(raw: &str) -> String {
    if !raw.starts_with('@') {
        return raw.to_string();
    }
    let wide: Vec<u16> = raw.encode_utf16().chain(std::iter::once(0)).collect();
    let mut out = vec![0u16; 260];
    let hr = unsafe {
        SHLoadIndirectString(
            wide.as_ptr(),
            out.as_mut_ptr(),
            out.len() as u32,
            std::ptr::null_mut(),
        )
    };
    if hr == 0 {
        let end = out.iter().position(|&c| c == 0).unwrap_or(out.len());
        let s = String::from_utf16_lossy(&out[..end]);
        let s = s.trim();
        if !s.is_empty() {
            return s.to_string();
        }
    }
    // No resources: English name is after the last comma.
    raw.rsplit(',').next().unwrap_or(raw).trim().to_string()
}

fn registry_active_guid() -> Option<String> {
    let root = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = root
        .open_subkey_with_flags(POWER_SCHEMES_KEY, KEY_READ)
        .ok()?;
    let guid: String = key.get_value("ActivePowerScheme").ok()?;
    let g = guid.trim().to_ascii_lowercase();
    if g.is_empty() {
        None
    } else {
        Some(g)
    }
}

fn registry_plan_name(guid: &str) -> Option<String> {
    let path = format!("{POWER_SCHEMES_KEY}\\{guid}");
    let raw = read_sz(Hive::Hklm, &path, "FriendlyName")?;
    let name = resolve_indirect(&raw);
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// GUID (lowercase) of the active power plan.
pub fn active_guid() -> Option<String> {
    if let Some(g) = registry_active_guid() {
        return Some(g);
    }
    let out = win::run_hidden("powercfg", &["/getactivescheme"]).ok()?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    win::extract_guids(&text).into_iter().next()
}

/// Name of the active power plan (as shown by Windows).
pub fn active_plan_name() -> String {
    if let Some(guid) = active_guid() {
        if let Some(name) = registry_plan_name(&guid) {
            return name;
        }
    }
    if let Ok(out) = win::run_hidden("powercfg", &["/getactivescheme"]) {
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        if let (Some(open), Some(close)) = (text.rfind('('), text.rfind(')')) {
            if close > open {
                let name = text[open + 1..close].trim();
                if !name.is_empty() {
                    return name.to_string();
                }
            }
        }
    }
    "Windows Power Plan".to_string()
}

/// Identifies the active plan kind from its GUID or, if it's a copy, from its name.
pub fn active_kind(name: &str) -> Option<PowerKind> {
    if let Some(guid) = active_guid() {
        if let Some(kind) = ALL_KINDS.iter().find(|k| k.guid() == guid) {
            return Some(*kind);
        }
    }
    // Custom plans or copies of Ultimate Performance: deduce from name.
    let n = name.to_lowercase();
    if n.contains("ultimate")
        || n.contains("maximum performance")
        || n.contains("máximo")
        || n.contains("maximo")
    {
        Some(PowerKind::Ultimate)
    } else if n.contains("high performance")
        || n.contains("alto rendimiento")
        || n.contains("rendimiento superior")
    {
        Some(PowerKind::High)
    } else if n.contains("saver")
        || n.contains("power saver")
        || n.contains("ahorro")
        || n.contains("economiz")
    {
        Some(PowerKind::Saver)
    } else if n.contains("balanced") || n.contains("equilibrad") {
        Some(PowerKind::Balanced)
    } else {
        None
    }
}

/// (name, kind) of the active power plan.
pub fn active_plan() -> (String, Option<PowerKind>) {
    let name = active_plan_name();
    let kind = active_kind(&name);
    (name, kind)
}

fn first_line(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(|l| l.trim())
        .find(|l| !l.is_empty())
        .unwrap_or("Unknown error")
        .chars()
        .take(160)
        .collect()
}

/// Activa un plan de energía por su GUID.
pub fn activate_guid(guid: &str) -> Result<(), String> {
    let out = win::run_hidden("powercfg", &["/setactive", guid])?;
    if out.status.success() {
        Ok(())
    } else {
        Err(first_line(&out.stderr))
    }
}

fn duplicate_and_activate(base_guid: &str) -> Result<(), String> {
    let out = win::run_hidden("powercfg", &["/duplicatescheme", base_guid])?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if !out.status.success() {
        return Err(format!(
            "Windows does not allow creating this power plan in your edition ({})",
            first_line(combined.as_bytes())
        ));
    }
    let guids = win::extract_guids(&combined);
    let Some(new_guid) = guids.first() else {
        return Err("Could not identify the new power plan.".to_string());
    };
    activate_guid(new_guid)
}

/// Activates a power plan. Creates a copy of the plan if it doesn't exist on the system.
pub fn set_power_plan(kind: PowerKind) -> Result<(), String> {
    let list = win::run_hidden("powercfg", &["/list"])?;
    let list_text = String::from_utf8_lossy(&list.stdout).to_lowercase();
    let guid = kind.guid();

    if !list_text.contains(guid) {
        if matches!(kind, PowerKind::Saver | PowerKind::Balanced) {
            // Base plans that Windows always includes; if missing, try to activate anyway.
            return activate_guid(guid);
        }
        return duplicate_and_activate(guid);
    }
    activate_guid(guid)
}
