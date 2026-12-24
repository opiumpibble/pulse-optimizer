## Pulse Optimizer v1.1.6 — Game Mode 2.0

### 🎮 New: Game Mode 2.0

New "Gaming / Game Mode" page with **per-game profiles** and **reversible boost**:

- **Automatic game detection** from Steam (`libraryfolders.vdf` + `appmanifest_*.acf`) and Epic Games manifests (JSON).
- **Manual `.exe` picker** for games not detected automatically (Win32 `GetOpenFileNameW`).
- **Per-game profiles:** process priority (Normal / Above Normal / High), CPU affinity, power plan (High Performance / Ultimate Performance) and launch URI.
- **Boost with one click or auto-boost:** when a game process starts the boost is applied; when it exits, everything is restored automatically (process polling every 1 second).
- **Boost actions:**
  - Power plan (original plan remembered and restored at the end)
  - Process priority of the game
  - Standby memory purge (`NtSetSystemInformation`)
  - Timer resolution to 0.5 ms (`NtSetTimerResolution`)
  - Notifications off (`HKCU\...\PushNotifications\ToastEnabled`)
  - Windows Update pause (`wuauserv`)
  - Background-app suspension (`NtSuspendProcess` / `NtResumeProcess` with resume on restore)
- **Background-app list** with toggles (OneDrive, Teams, Dropbox, Slack, Zoom, qBittorrent and more; browsers / Discord / Spotify off by default).
- **Boost state persisted to disk** (`boost_state.json`) for crash-safe restore on next start.
- **Last session history** (game, duration, actions applied).

### 🔧 Other changes
- New `Gamepad` icon in the sidebar navigation (8 entries).
- CLI `--page gaming` / `--pagina juego`.
- `power.rs`: new public `activate_guid()` function.
- `win.rs`: FFI for `NtSetTimerResolution` and `GetOpenFileNameW`.
- Version bump to **1.1.6**.

### ⚠️ Notes
- Some actions require running Pulse as administrator (power plan, Windows Update, standby memory purge). If not elevated, a warning banner appears on the page and those actions are skipped with a clear message.
- The boost is fully reversible: everything is restored when stopping Game Mode or closing the application.

### Download
Download `pulse-optimizer.exe` from the assets of this release.
