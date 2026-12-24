## Pulse Optimizer v1.1.9 — Game Mode English language fix

### 🐛 Fixed
- **UI language forced to English**: `main.rs` now initializes the i18n translator to `Language::En` so the app always starts in English regardless of the Windows system language. No Spanish text is hardcoded anywhere in the Game Mode page.

### 🎮 Game Mode 2.0 (unchanged from v1.1.8)
- Automatic game detection from Steam and Epic Games manifests.
- Manual `.exe` picker for games not detected automatically.
- Per-game profiles: process priority, CPU affinity, power plan, launch URI.
- Boost with one click or auto-boost (detects game process start/exit).
- Boost actions: power plan, process priority, CPU affinity, standby memory purge, timer resolution 0.5 ms, notifications off, Windows Update pause, background-app suspension.
- Background-app list with toggles.
- Boost state persisted to disk for crash-safe restore.
- Last session history.
- New `Gamepad` nav icon; `--page gaming` CLI support.
- Scrollable page (mouse wheel works).

### ⚠️ Notes
- Some actions require running Pulse as administrator. If not elevated, a warning banner appears on the page.
- The boost is fully reversible: everything is restored when stopping Game Mode or closing the application.

### Download
Download `pulse-optimizer.exe` from the assets of this release.
