## Pulse Optimizer v1.1.8 — Game Mode translation fix

### 🐛 Fixed
- **Game Mode translations**: all English UI strings were accidentally in Spanish (e.g. "Modo Juego", "Activar boost", "Estado"). The `en` i18n map now uses English text; Spanish remains in the `es` map. The page displays in **English by default** (or Spanish if your Windows language is set to Spanish).

### 🎮 Game Mode 2.0 (unchanged from v1.1.7)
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
