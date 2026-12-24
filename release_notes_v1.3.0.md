## Pulse Optimizer v1.3.0 — Stability, Security & Reversibility

### 🛡️ Backup & Data Safety
- **Atomic file writes**: all JSON config files now use temp-file + rename
  pattern to prevent corruption if the process crashes during write
- **Backup reliability**: BackupStore::save(), Settings::save(),
  ServicesConfig::save(), gaming config and boost state all use atomic writes
- **Spanish error messages** in backup.rs replaced with English

### 🎮 Gaming Mode
- **Stale boost recovery**: boost state is recovered on startup after
  unexpected shutdown; user is notified via toast
- **Corrupted boost_state.json** handled gracefully (removed, not fatal)
- **AMOLED persists** when changing accent color (set_accent respects
  appearance_style)

### 🖥️ Windows Services
- **revert_all() now restarts services** that were stopped by the Gamer
  preset, not just restores start types
- ServicesConfig tracks which services were actively running when stopped
- ServicesConfig::save() uses atomic writes

### 📋 Registry Tweaks
- **TCP tweaks revert safely**: original values saved before changing,
  restored on revert (not destructive delete)
- **Conflict detection**: conflicting_tweaks() detects when two active
  tweaks modify the same registry value
- **Profile rollback**: apply_profile() rolls back already-applied tweaks
  if a later tweak in the profile fails
- New apply_tunsafe() wrapper with conflict detection

### 🔒 CI/CD Security
- All GitHub Actions pinned to specific versions
- CodeQL security scanning added
- Dependency Review added
- Weekly scheduled security scan
- Build job permissions reduced (contents: read, security-events: write)

### ⚡ Performance
- UI repaint interval: 150ms → 1000ms (fewer CPU wakeups)
- Removed duplicate System::new() in free_ram thread

### 🎨 UI
- Title bar at 48px with exact_size() enforcement
- All UI strings in English by default

### Download
Download `pulse-optimizer.exe` from the assets of this release.
