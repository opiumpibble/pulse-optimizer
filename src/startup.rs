//! Startup programs: read and enable/disable via `StartupApproved`
//! (same mechanism used by Windows Task Manager).

use std::path::PathBuf;

use crate::backup::{enum_values, read_binary, write_binary, Hive};
use crate::format::{app_data_roaming, program_data};
use crate::win;

const RUN_USER: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_MACHINE: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_MACHINE_32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_RUN: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const APPROVED_RUN32: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32";
const APPROVED_FOLDER: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder";

#[derive(Clone, Debug)]
pub struct StartupEntry {
    pub name: String,
    pub command: String,
    pub source: &'static str,
    pub enabled: bool,
    pub requires_admin: bool,
    pub hive: Hive,
    pub approval_path: &'static str,
    pub value_name: String,
}

fn decode_sz(bytes: &[u8]) -> String {
    let mut units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    while units.last() == Some(&0) {
        units.pop();
    }
    String::from_utf16_lossy(&units)
}

fn approval_enabled(hive: Hive, path: &str, name: &str) -> bool {
    match read_binary(hive, path, name) {
        Some(bytes) => bytes.first().map(|b| (b & 1) == 0).unwrap_or(true),
        None => true,
    }
}

fn collect_run_entries(
    out: &mut Vec<StartupEntry>,
    hive: Hive,
    run_path: &str,
    approval_path: &'static str,
    source: &'static str,
    requires_admin: bool,
) {
    for (name, raw) in enum_values(hive, run_path) {
        if name.is_empty() {
            continue;
        }
        let command = decode_sz(&raw.bytes).trim().to_string();
        if command.is_empty() {
            continue;
        }
        let enabled = approval_enabled(hive, approval_path, &name);
        out.push(StartupEntry {
            name: name.clone(),
            command,
            source,
            enabled,
            requires_admin,
            hive,
            approval_path,
            value_name: name,
        });
    }
}

fn collect_folder_entries(
    out: &mut Vec<StartupEntry>,
    dir: PathBuf,
    hive: Hive,
    source: &'static str,
    requires_admin: bool,
) {
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let file_name = entry.file_name().to_string_lossy().to_string();
        if file_name.eq_ignore_ascii_case("desktop.ini") {
            continue;
        }
        out.push(StartupEntry {
            name: pretty_name(&file_name),
            command: path.to_string_lossy().to_string(),
            source,
            enabled: approval_enabled(hive, APPROVED_FOLDER, &file_name),
            requires_admin,
            hive,
            approval_path: APPROVED_FOLDER,
            value_name: file_name,
        });
    }
}

fn pretty_name(file_name: &str) -> String {
    let lowered = file_name.to_lowercase();
    for ext in [".lnk", ".url", ".exe", ".bat", ".cmd", ".vbs"] {
        if lowered.ends_with(ext) {
            return file_name[..file_name.len() - ext.len()].to_string();
        }
    }
    file_name.to_string()
}

/// Loads all startup entries for the current user and system.
pub fn load_entries() -> Vec<StartupEntry> {
    let mut entries: Vec<StartupEntry> = Vec::new();

    collect_run_entries(
        &mut entries,
        Hive::Hkcu,
        RUN_USER,
        APPROVED_RUN,
        "Registry · User",
        false,
    );
    collect_run_entries(
        &mut entries,
        Hive::Hklm,
        RUN_MACHINE,
        APPROVED_RUN,
        "Registry · System",
        true,
    );
    collect_run_entries(
        &mut entries,
        Hive::Hklm,
        RUN_MACHINE_32,
        APPROVED_RUN32,
        "Registry · System (32-bit)",
        true,
    );

    let user_startup = app_data_roaming()
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Startup");
    collect_folder_entries(
        &mut entries,
        user_startup,
        Hive::Hkcu,
        "Startup Folder · User",
        false,
    );

    let common_startup = program_data()
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Startup");
    collect_folder_entries(
        &mut entries,
        common_startup,
        Hive::Hklm,
        "Startup Folder · System",
        true,
    );

    entries.sort_by(|a, b| {
        b.enabled
            .cmp(&a.enabled)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries
}

/// Enables or disables a startup entry. Returns a readable error if it fails.
pub fn set_enabled(entry: &StartupEntry, enable: bool) -> Result<(), String> {
    if entry.requires_admin && !win::is_admin() {
        return Err("This is a system entry. Run Pulse as administrator to change it.".to_string());
    }
    let mut bytes = [0u8; 12];
    bytes[0] = if enable { 0x02 } else { 0x03 };
    write_binary(entry.hive, entry.approval_path, &entry.value_name, &bytes)
        .map_err(|e| format!("Failed to change state of '{}': {}", entry.name, e))
}
