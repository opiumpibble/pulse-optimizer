# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.1.5] - 2026-12-24

### Added
- **Custom borderless title bar** (Linear-inspired): macOS-style red/yellow/green window controls with hover glyphs, back/forward page history, history popup with recent pages, vertical separator aligned with the sidebar, and a draggable empty area (double-click to maximize/restore).
- **Bundled Inter font** (Regular/Medium/SemiBold/Bold, SIL OFL) with Segoe UI fallback.

### Changed
- **Linear-inspired dark UI redesign**: charcoal palette (`#202124`, `#18191B`), subtle borders (`#303236`), cyan accent (`#8DEBFF`), flat cards and compact spacing across all seven pages (Dashboard, Cleanup, Optimize, Startup, Processes, Network, Settings).
- Flatter widgets: buttons, chips, badges, toggles, checkboxes, search boxes, charts and rings.
- Sidebar redesigned: compact brand, animated hover/selection states, dynamic version label (`v1.1.5`), full-width admin relaunch button.
- Window icon redrawn in the new charcoal + cyan style.

### Fixed
- Processes table header shows "Process" instead of a duplicated "Action" label.
- Language card in Settings shows its own description instead of the monitor description.
- Restore-backups button in Settings now follows the selected language.
- Version shown in Settings is read from the package version instead of a hardcoded `1.0.0`.

## [1.0.0] - 2024-12-23

### Added
- Initial release of Pulse Optimizer
- System monitoring (CPU, RAM, GPU, Disk)
- File cleanup (8 categories)
- 14 reversible Registry tweaks (Gaming, Privacy, Interface, Network)
- Power plan management
- Startup manager
- Process viewer
- Network & DNS configuration with latency benchmark
- English/Spanish localization
- Dark navy theme with custom vector icons
