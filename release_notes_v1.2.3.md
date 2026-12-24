## Pulse Optimizer v1.2.3 — Title bar height

### 📐 UI
- **Title bar height adjusted**: `TITLE_BAR_HEIGHT` changed from 64.0 to 48.0 for a more compact title bar while keeping all controls functional.

### 🆕 Features included from v1.2.2
- **UI language truly forced to English**: `GamingAdminRequiredDesc` and `ServicesAdminRequired` in the `en` i18n map use English text; Spanish stays in the `es` map only.
- `main.rs` forces `i18n::init_language(Language::En)` at startup.
- **Services page**: query service state, enable/disable with toggle, risk labels, Gamer preset, Revert all, crash-safe persistence to `services.json`.

### ⚠️ Notes
- Some service changes require running Pulse as administrator.
- All changes are fully reversible.

### Download
Download `pulse-optimizer.exe` from the assets of this release.
