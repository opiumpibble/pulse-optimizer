//! Ajustes persistentes de la aplicación.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::backup::atomic_write;
use crate::format::data_dir;
use crate::i18n::Language;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// Índice del color de acento (ver `theme::ACCENTS`).
    #[serde(default)]
    pub accent: usize,
    /// Intervalo de refresco del monitor en segundos (1..=10).
    #[serde(default = "default_refresh")]
    pub refresh_secs: u64,
    /// Idioma de la interfaz.
    #[serde(default)]
    pub language: Language,
    /// Estilo de apariencia: 0 = Dark (Linear), 1 = AMOLED (pure black).
    #[serde(default)]
    pub appearance_style: usize,
}

fn default_refresh() -> u64 {
    1
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            accent: 0,
            refresh_secs: 1,
            language: Language::En,
            appearance_style: 0,
        }
    }
}

impl Settings {
    pub fn path() -> PathBuf {
        data_dir().join("settings.json")
    }

    pub fn load() -> Self {
        let mut s = std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|txt| serde_json::from_str::<Settings>(&txt).ok())
            .unwrap_or_default();
        if s.refresh_secs == 0 || s.refresh_secs > 10 {
            s.refresh_secs = 1;
        }
        s.accent %= crate::theme::ACCENTS.len();
        s
    }

    pub fn save(&self) -> Result<(), String> {
        let txt = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        atomic_write(Self::path().as_path(), txt.as_bytes())
            .map_err(|e| format!("could not save settings.json: {e}"))
    }
}
