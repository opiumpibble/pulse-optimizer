## Pulse Optimizer v1.2.5 — AMOLED persists on accent change

### 🐛 Fixed
- **AMOLED persists when changing accent color**: `set_accent` now checks the current `appearance_style` and recreates the AMOLED palette instead of always falling back to Dark. Switching from Cyan to Violet (or any other accent) keeps AMOLED active.
- **Toast text in English**: accent change notification now says "Accent color" instead of Spanish.

### 🆕 Features included from v1.2.4
- **AMOLED appearance style**: pure black (#000000) surfaces in Settings > Appearance.
- Choose between Dark (charcoal) and AMOLED.
- Preference saved to settings.json and restored on next start.
- All accent colors preserved in AMOLED mode.
- UI language forced to English by default.
- Services page with risk labels, Gamer preset, Revert all.

### ⚠️ Notes
- Some service changes require running Pulse as administrator.
- All changes are fully reversible.

### Download
Download `pulse-optimizer.exe` from the assets of this release.
