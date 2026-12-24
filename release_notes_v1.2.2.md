## Pulse Optimizer v1.2.2 — Language + Title bar fixes (rebuilt)

### 🐛 Fixed
- **UI language truly forced to English**: `GamingAdminRequiredDesc` and `ServicesAdminRequired` in the `en` i18n map were accidentally in Spanish ("Requiere administrador"). Now both maps use proper English text ("Administrator required"), and Spanish stays in the `es` map only. No Spanish text is shown when the app starts in English.
- **Title bar taller**: `TITLE_BAR_HEIGHT` changed from 44.0 to 64.0, and the panel now uses `.exact_size()` so the height actually takes effect.
- `main.rs` forces `i18n::init_language(Language::En)` at startup so the app always begins in English regardless of Windows system language.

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
