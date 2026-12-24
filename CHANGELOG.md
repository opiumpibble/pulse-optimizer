# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.4.0] - 2026-12-24

### Fixed
- **Backup safety**: `BackupStore::load()` now returns `Result` instead of silently replacing corrupted `backups.json` with an empty store. Corrupted files are preserved for manual recovery.
- **Backup-before-write**: `apply_tweak()` now persists backups to disk before any Registry modification. If backup persistence fails, the operation is aborted with no Registry changes.
- **Tweak rollback**: `apply_tweak()` rolls back all already-applied changes if any individual write fails, preventing partial application.
- **Profile rollback**: `apply_profile()` rolls back previously applied tweaks if a later tweak in the profile fails.
- **TCP tweak revert**: Original registry values are saved before changes, enabling proper restoration on revert (not destructive delete).
- **Tweak conflict detection**: `conflicting_tweaks()` detects when two active tweaks modify the same registry value; `apply_tunsafe()` wrapper enforces this.
- **Gaming Mode crash safety**: Boost state is persisted to disk before any system changes. If persistence fails, the boost is aborted. If any boost action fails, previously applied changes are rolled back. Corrupted `boost_state.json` is preserved, not deleted.
- **Windows Services**: `ServicesConfig::save()` returns errors. Original service configs are persisted before modification. Services are only recorded as stopped when stopping succeeds. `revert_all()` preserves failed restoration entries for retry.
- **Language**: `main.rs` now respects the user's saved language preference instead of forcing English.
- **CI/CD**: CodeQL matrix configured with `language: ['rust']`; least-privilege permissions on all jobs.

### Added
- **Tests**: 27 unit tests covering backup persistence failures, corrupted JSON, rollback, partial failures, service restoration, and tweak conflict detection.

## [1.3.0] - 2026-12-24

### Added
- **Atomic file writes**: all JSON config files (settings.json, backups.json,
  gaming.json, services.json, boost_state.json) now use temp-file + rename
  to prevent corruption on crash during write
- **Gaming Mode recovery**: stale boost state is recovered on startup with
  user notification; corrupted boost_state.json is handled gracefully
- **Services revert**: revert_all() now restarts services that were stopped
  by the Gamer preset, not just restores start types
- **Tweak conflict detection**: new conflicting_tweaks() and apply_tunsafe()
  prevent applying tweaks that overlap with active tweaks
- **Profile rollback**: apply_profile() rolls back previously applied tweaks
  if a later tweak in the profile fails
- **TCP tweak revert**: saves original values instead of destructive delete

### Fixed
- **Backup reliability**: BackupStore::save() uses atomic writes
- **Registry safety**: Spanish error messages replaced with English
- **AMOLED persistence**: set_accent() respects appearance_style (no longer
  reverts to Dark when changing accent color)
- **Title bar**: TITLE_BAR_HEIGHT at 48px with exact_size() enforcement

### CI/CD
- All GitHub Actions pinned to specific versions
- Added CodeQL security scanning
- Added Dependency Review
- Weekly scheduled security scans

### Performance
- UI repaint interval: 150ms → 1000ms
- Removed duplicate System::new() in free_ram thread

## [1.2.5] - 2026-12-24

### Fixed
- **AMOLED persists when changing accent color**: `set_accent` now respects the current `appearance_style` and recreates the AMOLED palette instead of always falling back to Dark.
- **Toast text in English**: accent change notification now says "Accent color" instead of Spanish.

## [1.2.4] - 2026-12-24

### Added
- **Appearance style**: new "AMOLED" display style with pure black (#000000) surfaces to turn off pixels on OLED screens. Choose between Dark (charcoal) and AMOLED in Settings > Appearance.
- AMOLED palette: pure black backgrounds, subtle dark gray borders, white/gray text for maximum contrast, all accent colors preserved.

## [1.2.3] - 2026-12-24

### Fixed
- **Title bar height adjusted**: `TITLE_BAR_HEIGHT` changed from 64.0 to 48.0 for a more compact title bar while keeping all controls functional.

## [1.2.2] - 2026-12-24

### Fixed
- **UI language truly forced to English**: `GamingAdminRequiredDesc` and `ServicesAdminRequired` in the `en` i18n map were accidentally in Spanish. Now the English map uses English text, and Spanish stays in the `es` map.
- **Title bar taller**: `TITLE_BAR_HEIGHT` changed from 44.0 to 64.0, and the panel now uses `.exact_size()` so the height actually takes effect.
- `main.rs` forces `i18n::init_language(Language::En)` at startup so the app always begins in English regardless of Windows system language.

## [1.2.1] - 2026-12-24

### Fixed
- **Services page now scrollable**: wrapped the whole page body in `ScrollArea::vertical()` so the mouse wheel works and all services are reachable.
- **UI language forced to English**: `main.rs` initializes i18n to `Language::En` so the app always starts in English regardless of the Windows system language. No Spanish text is hardcoded anywhere in the Services page.

## [1.2.0] - 2026-12-24

### Added
- **Category 1: Windows Services** — new Services page with risk labels (Safe / Caution / Do Not Touch).
  - Query service state (Running / Stopped) and start type (Automatic / Manual / Disabled).
  - Enable/disable services with a toggle (changes start type, stops/starts the service).
  - Per-service risk badge: Safe (green), Caution (amber), Do Not Touch (red).
  - Filter by category: All / Safe / Caution / Do Not Touch.
  - **Gamer preset**: disables Safe and Caution services marked as gamer-safe (DiagTrack, dmwappushservice, WMPNetworkSvc, RemoteRegistry, wuauserv, SysMain). Never touches Do Not Touch services (WinDefend, Firewall, RPC, Plug and Play).
  - **Revert all**: restores all original service start types changed by Pulse.
  - All changes persisted to `services.json` for crash-safe restore on next start.
  - Full English UI with Spanish translations via i18n.

## [1.1.9] - 2026-12-24

### Fixed
- **UI language forced to English**: `main.rs` now initializes the i18n translator to `Language::En` so the app always starts in English regardless of the Windows system language. No Spanish text is hardcoded anywhere in the Game Mode page.

## [1.1.8] - 2026-12-24

### Fixed
- **Game Mode translations**: all English UI strings were accidentally in Spanish. The `en` map now uses English text; Spanish remains in the `es` map. The page displays in English by default (or Spanish if your Windows language is set to Spanish).

## [1.1.7] - 2026-12-24

### Fixed
- **Game Mode page now scrollable**: wrapped the whole page body in `ScrollArea::vertical()` so the mouse wheel works and all cards (boost actions, games list, background apps, last session) are reachable.
- All UI strings are English by default with ES translations via i18n; no hardcoded Spanish text remains visible.

## [1.1.6] - 2026-12-24

### Added
- **Modo Juego 2.0**: nueva página "Gaming/Modo Juego" con perfiles por juego y boost reversible.
  - Detección automática de juegos instalados en Steam (`libraryfolders.vdf` + `appmanifest_*.acf`) y Epic Games (manifests JSON).
  - Selector de `.exe` manual para juegos no detectados (Win32 `GetOpenFileNameW`).
  - Per-gamer profiles: prioridad de proceso (Normal/Above Normal/High), afinidad de CPU (núcleos seleccionables), plan de energía (Alto rendimiento / Máximo rendimiento) y URI de lanzamiento.
  - Boost con un clic o **auto-boost**: al detectar que un juego arranca se aplica el boost y al cerrarlo se restaura todo automáticamente (polling de procesos cada 1 s).
  - Acciones del boost: plan de energía (se recuerda y restaura el plan previo), prioridad del proceso, purga de memoria en espera (`NtSetSystemInformation` `MemoryPurgeStandbyList`), temporizador a 0.5 ms (`NtSetTimerResolution`), silencio de notificaciones (`HKCU\...\PushNotifications\ToastEnabled`), pausa de Windows Update (`wuauserv` vía `sc.exe`/Service Control Manager) y suspensión de apps de fondo (`NtSuspendProcess`/`NtResumeProcess` con reanudación al terminar).
  - Lista de apps en segundo plano con toggles (OneDrive, Teams, Dropbox, Slack, Zoom, qBittorrent y más; navegadores/Discord/Spotify desactivados por defecto).
  - Estado de boost persistido en disco (`boost_state.json`) para restauración segura ante cierres inesperados y recuperación al siguiente arranque.
  - Historial de la última sesión (juego, duración, acciones aplicadas).
- Nuevo icono `Gamepad` en la barra de navegación.
- CLI `--page gaming` / `--pagina juego` para abrir directamente la página de Modo Juego.

### Changed
- Sidebar con 8 entradas (añadida "Juego" entre Optimizar e Inicio).
- `power.rs`: nueva función pública `activate_guid()`.
- `win.rs`: añadidos FFI de `NtSetTimerResolution` y `GetOpenFileNameW` (selector de ejecutables).
- `gaming.rs`: nuevo módulo con modelo de datos (`GamingConfig`, `GameProfile`, `BgApp`, `BoostPersist`), descubrimiento Steam/Epic, lógica de boost/restauración y pruebas unitarias.

## [1.1.5] - 2026-12-24

### Added
- **Custom borderless title bar** (Linear-inspired): macOS-style red/yellow/green window controls with hover glyphs, back/forward page history, history popup with recent pages, vertical separator aligned with the sidebar, and a draggable empty area (double-click to maximize/restore).
- **Bundled Inter font** (Regular/Medium/SemiBold/Bold, SIL OFL) with Segoe UI fallback.

### Changed
- **Linear-inspired dark UI redesign**: charcoal palette (`#202124`, `#18191B`), subtle borders (`#303236`), cyan accent (`#8DEBFF`), flat cards and compact spacing across all seven pages (Dashboard, Cleanup, Optimize, Startup, Processes, Network, Settings).
- Flatter widgets: buttons, chips, badges, toggles, checkboxes, search boxes, charts and rings.
- Sidebar redesigned: compact brand, animated hover/selection states, dynamic version label (`v1.1.5`), full-width admin relaunch button.
- Window icon redrawn in the new charcoal + cyan style.

### Fixed
- Processes table header shows "Process" instead of a duplicated "Action" label.
- Language card in Settings shows its own description instead of the monitor description.
- Restore-backups button in Settings now follows the selected language.
- Version shown in Settings is read from the package version instead of a hardcoded `1.0.0`.

## [1.0.0] - 2024-12-23

### Added
- Initial release of Pulse Optimizer
- System monitoring (CPU, RAM, GPU, Disk)
- File cleanup (8 categories)
- 14 reversible Registry tweaks (Gaming, Privacy, Interface, Network)
- Power plan management
- Startup manager
- Process viewer
- Network & DNS configuration with latency benchmark
- English/Spanish localization
- Dark navy theme with custom vector icons
