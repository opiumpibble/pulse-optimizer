## Pulse Optimizer v1.2.0 — Category 1: Windows Services

### 🆕 Added: Windows Services management

New **Services** page with risk-based service control:

- **Query service state**: see if each service is Running or Stopped, and its start type (Automatic / Manual / Disabled).
- **Enable/disable with one click**: toggle changes the start type and stops/starts the service automatically.
- **Risk labels**: Safe (green), Caution (amber), Do Not Touch (red) — so you know what's safe to change.
- **Category filter**: All / Safe / Caution / Do Not Touch.
- **Gamer preset**: one-click disable of gaming-safe services (telemetry, Windows Update, SysMain, media sharing, remote registry, etc.). Never touches critical services (Windows Defender, Firewall, RPC, Plug and Play).
- **Revert all**: restores every original start type changed by Pulse.
- **Crash-safe**: all changes persisted to `services.json` for restore on next start.
- **English by default** with Spanish translations via i18n.

### ⚠️ Notes
- Some service changes require running Pulse as administrator. A warning banner appears if not elevated.
- All changes are fully reversible.

### Download
Download `pulse-optimizer.exe` from the assets of this release.
