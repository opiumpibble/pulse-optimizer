## Pulse Optimizer v1.2.1 — Services page fixes

### 🐛 Fixed
- **Services page now scrollable**: the whole page body is wrapped in `ScrollArea::vertical()`, so the mouse wheel works and all services are reachable.
- **UI language forced to English**: `main.rs` initializes the i18n translator to `Language::En` so the app always starts in English regardless of the Windows system language. No Spanish text is hardcoded anywhere in the Services page.

### 🆕 Services page (from v1.2.0)
- Query service state (Running / Stopped) and start type (Automatic / Manual / Disabled).
- Enable/disable services with a toggle (changes start type, stops/starts the service).
- Per-service risk badge: Safe (green), Caution (amber), Do Not Touch (red).
- Filter by category: All / Safe / Caution / Do Not Touch.
- **Gamer preset**: one-click disable of gaming-safe services (never touches Do Not Touch services like Windows Defender, Firewall, RPC, Plug and Play).
- **Revert all**: restores all original service start types changed by Pulse.
- **Crash-safe**: all changes persisted to `services.json` for restore on next start.

### ⚠️ Notes
- Some service changes require running Pulse as administrator. A warning banner appears if not elevated.
- All changes are fully reversible.

### Download
Download `pulse-optimizer.exe` from the assets of this release.
