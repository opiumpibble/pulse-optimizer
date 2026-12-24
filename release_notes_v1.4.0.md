## Pulse Optimizer v1.4.0 — Reliability & Safety Pass

### 🛡️ Backup Safety
- **Atomic writes confirmed**: all JSON config files (settings.json, backups.json, gaming.json, services.json, boost_state.json) use temp-file + rename
- **Corrupted backups.json**: `BackupStore::load()` now returns `Result` instead of silently replacing with empty store. Corrupted files are preserved for manual recovery
- **Backup persistence verified before any Registry change**: `apply_tweak()` writes backups to disk before modifying the Registry. If persistence fails, the operation is aborted with no changes

### 🎮 Gaming Mode — Crash Safety
- **Persist before apply**: Boost state (`boost_state.json`) is persisted before any system changes. If persistence fails, the boost is aborted entirely
- **Rollback on failure**: If any boost action fails (power plan, priority, affinity, etc.), previously applied changes are rolled back
- **Corrupted state preserved**: Corrupted `boost_state.json` is preserved, not deleted, for manual recovery
- **Recovery notification**: User is notified via toast when a stale boost is recovered on startup

### 🖥️ Windows Services
- **Persist before modify**: Original service start types are saved before any changes
- **Save returns errors**: `ServicesConfig::save()` now returns `Result<(), String>`
- **Accurate suspension tracking**: Services are only recorded as "stopped" when the stop call succeeds
- **Failed entries preserved**: `revert_all()` keeps failed restoration entries for retry
- **Stopped services restarted**: `revert_all()` restarts services that were stopped by the Gamer preset

### 📋 Registry Tweaks
- **TCP tweak revert**: Original values saved before changing; restored on revert (not destructive delete)
- **Conflict detection**: `conflicting_tweaks()` detects overlapping registry changes between active tweaks
- **Profile rollback**: `apply_profile()` rolls back already-applied tweaks if a later tweak fails
- **Safe wrapper**: `apply_tunsafe()` enforces conflict detection before applying

### 🌐 Language
- **User preference respected**: `main.rs` now uses `settings.language` instead of forcing English

### 🔒 CI/CD
- CodeQL matrix configured with `language: ['rust']`
- Least-privilege permissions on all CI jobs
- Dependency Review added

### 🧪 Tests (27 total)
- Backup: atomic write round-trip, corrupted JSON handling, backup/restore cycle, duplicate prevention
- Tweaks: conflict detection, unknown ID errors, profile rollback structure
- Services: config round-trip, corrupted JSON error, risk filtering, start type/state roundtrips

### ⚠️ Notes
- Some service changes require running Pulse as administrator
- All changes are fully reversible

### Download
Download `pulse-optimizer.exe` from the assets of this release.
