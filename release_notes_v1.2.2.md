## Pulse Optimizer v1.2.2 — Language + Title bar fixes

### 🐛 Fixed
- **UI language truly forced to English**: The `GamingAdminRequiredDesc` entry in the `en` i18n map was accidentally in Spanish ("Algunas acciones..."). Now the English map uses English text, and Spanish stays in the `es` map. No Spanish text is shown when the app starts in English.
- `main.rs` forces `i18n::init_language(Language::En)` at startup so the app always begins in English regardless of the Windows system language.

### 📐 UI
- **Title bar taller**: increased `TITLE_BAR_HEIGHT` from 44.0 to 56.0 for more vertical space in the custom borderless title bar.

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
