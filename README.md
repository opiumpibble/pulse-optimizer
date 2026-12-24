<p align="center">
  <img src="assets/banner.jpg" alt="Pulse Optimizer - Windows System Optimizer" width="100%"/>
</p>

# Pulse Optimizer

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Windows 10" />
  <img src="https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust" />
  <img src="https://img.shields.io/badge/UI-egui-blue?style=flat-square" alt="UI egui" />
  <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="License MIT" />
  <img src="https://img.shields.io/badge/CI-passing-brightgreen?style=flat-square&logo=githubactions" alt="CI Status" />
</p>

<p align="center">
  <strong>A cleaner Windows. A faster workflow. Complete control.</strong><br />
  A lightweight system management and optimization tool built with Rust.
</p>

<p align="center">
  <a href="#overview">Overview</a> •
  <a href="#features">Features</a> •
  <a href="#installation">Installation</a> •
  <a href="#usage">Usage</a> •
  <a href="#safety">Safety</a> •
  <a href="#contributors">Contributors</a>
</p>

---

## Overview

**Pulse Optimizer** is a lightweight Windows optimization utility designed to simplify system maintenance, improve configuration management, and give users greater control over their PCs.

Built entirely with **Rust** and powered by **egui**, Pulse brings essential system management tools together in one modern, intuitive interface.

Instead of relying on multiple utilities, Pulse provides a centralized environment for monitoring hardware, cleaning unnecessary files, managing startup applications, configuring network settings, and applying Windows tweaks.

No unnecessary complexity. Just the tools you need.

---

## Features

### System Monitoring

Get a real-time overview of your hardware and system resources.

- CPU utilization monitoring
- RAM usage statistics
- GPU monitoring
- Disk activity monitoring
- Live performance charts

### System Cleanup

Free up unnecessary storage with eight dedicated cleanup categories.

- Temporary files
- Browser cache
- Shader cache
- Recycle Bin
- Additional system cleanup categories
- Background scanning before cleanup

### Windows Tweaks

Take control of Windows configuration with 14 reversible Registry tweaks.

Organized into four categories:

- **Gaming:** Gaming-related system configuration
- **Privacy:** Windows privacy and telemetry settings
- **Interface:** Windows interface customization
- **Network:** Network-related configuration

Automatic Registry backups help preserve the original configuration before applying changes.

### Power Management

Manage Windows power plans directly from Pulse.

| Power Plan | Description |
|---|---|
| Power Saver | Prioritizes energy efficiency |
| Balanced | Balances performance and power consumption |
| High Performance | Prioritizes system performance |
| Ultimate Performance | Makes the Ultimate Performance plan available when supported |

### Gaming Mode 2.0

Boost your system while playing and restore everything when you finish.

- Automatic game detection from Steam (`libraryfolders.vdf` + `appmanifest_*.acf`) and Epic Games manifests.
- Manual `.exe` picker for games not detected automatically.
- Per-game profiles: process priority, CPU affinity, power plan (High / Ultimate Performance) and launch URI.
- **Boost with one click or auto-boost:** when a game process starts, the boost is applied; when it exits, everything is restored automatically (process polling every 1 s).
- Boost actions: power plan (original plan remembered and restored), process priority, standby memory purge (`NtSetSystemInformation`), timer resolution to 0.5 ms (`NtSetTimerResolution`), notifications off (`HKCU\...\PushNotifications\ToastEnabled`), Windows Update pause (`wuauserv`), and background-app suspension (`NtSuspendProcess`/`NtResumeProcess` with resume on restore).
- Background-app list with toggles (OneDrive, Teams, Dropbox, Slack, Zoom, qBittorrent and more; browsers/Discord/Spotify off by default).
- Boost state persisted to disk (`boost_state.json`) for crash-safe restore on next start.
- Last session history (game, duration, actions applied).

### Startup Manager

Manage applications that launch automatically with Windows.

- View startup entries
- Enable or disable startup applications
- Manage startup states through Windows StartupApproved
- Similar functionality to Windows Task Manager

### Process Manager

Inspect and manage currently running processes.

- View running processes
- Sortable process table
- Terminate processes
- Confirmation before terminating a process

### Network & DNS

Configure DNS providers and benchmark their latency.

Available DNS presets:

| Provider | Primary DNS | Secondary DNS |
|---|---|---|
| Cloudflare | `1.1.1.1` | `1.0.0.1` |
| Google | `8.8.8.8` | `8.8.4.4` |
| Quad9 | `9.9.9.9` | `149.112.112.112` |
| OpenDNS | `208.67.222.222` | `208.67.220.220` |

Additional functionality:
- DNS configuration
- Latency benchmarking
- Network adapter management

### Modern User Interface

Designed to be simple, clean, and easy to navigate.

- Modern dark navy theme
- Custom vector icons
- Lightweight egui interface
- English and Spanish localization
- Persistent application settings

---

## Installation

### Download

Download the latest available executable from the repository's [Releases](https://github.com/opiumpibble/pulse-optimizer/releases) page.

If no release is available, build Pulse from source.

### Build from Source

**Requirements:**
- Windows 10
- Rust and Cargo installed
- Internet connection for downloading dependencies

Clone the repository:

```bash
git clone https://github.com/opiumpibble/pulse-optimizer.git
cd pulse-optimizer
```

Build the optimized executable:

```bash
cargo build --release
```

Your executable will be located at:

```text
target/release/pulse-optimizer.exe
```

The release binary is approximately 8 MB.

---

## Usage

Launch Pulse normally:

```bash
pulse-optimizer.exe
```

### Command Line Arguments

Pulse supports command-line arguments to navigate directly to specific sections.

| Argument | Destination |
|---|---|
| `--page dashboard` | System Overview |
| `--page cleanup` | File Cleanup |
| `--page optimize` | Windows Optimization |
| `--page startup` | Startup Manager |
| `--page processes` | Process Manager |
| `--page network` | Network & DNS |
| `--page settings` | Application Settings |

Example:

```bash
pulse-optimizer.exe --page dashboard
```

Spanish aliases are also supported through `--pagina`.

### Diagnostic Mode

Run system diagnostics without applying configuration changes:

```bash
pulse-optimizer.exe --diagnostic
```

Spanish alias:

```bash
pulse-optimizer.exe --diagnostico
```

### Help

Display available command-line options:

```bash
pulse-optimizer.exe --help
```

---

## Administrator Permissions

Some operations require elevated Windows privileges through UAC.

Administrator access is required for certain operations, including:

- Hardware-Accelerated GPU Scheduling (HAGS) configuration
- Windows telemetry settings
- TCP configuration
- System power plan management
- Network adapter DNS changes
- System-wide startup entries
- Windows temporary file cleanup

When elevated permissions are needed, Pulse displays a notification with an option to restart as Administrator.

Features that do not require elevated permissions remain available without administrator access.

---

## Safety

Pulse is designed to give users control over their system configuration.

Important considerations:

- Registry tweaks are reversible
- Automatic Registry backups are created before applying tweaks
- Cleanup operations are organized into separate categories
- Process termination requires confirmation
- Diagnostic mode is read-only

**Disclaimer:** Windows optimization results depend on hardware, drivers, operating system configuration, and background applications. Pulse does not guarantee specific FPS increases, lower latency, or measurable performance improvements.

Always review system changes before applying them.

---

## Technical Details

| Component | Technology |
|---|---|
| Programming Language | Rust |
| GUI Framework | egui |
| System Configuration | Windows Registry |
| Operating System | Windows 10 |
| Tested Windows Build | 19045 |
| Localization | English / Spanish |
| License | MIT |

---

## License

Pulse Optimizer is distributed under the **MIT License**.

See the [LICENSE](LICENSE) file for details.

---

## Contributors

<p align="center">
  <a href="https://github.com/opiumpibble">
    <img src="https://avatars.githubusercontent.com/u/372625603?v=4" width="80" height="80" style="border-radius: 50%;" alt="opiumpibble" />
  </a>
  <br />
  <strong>opiumpibble</strong> (Lekins) — Creator & Maintainer<br />
  <sub>Argentina 🇦🇷 • Discord: lowkeyopium</sub>
</p>

---

<p align="center">
  <br />
  <strong>PULSE OPTIMIZER</strong><br />
  <sub>Built with Rust. Designed for control.</sub><br /><br />
  <a href="https://github.com/opiumpibble/pulse-optimizer">View Repository</a> ·
  <a href="https://github.com/opiumpibble/pulse-optimizer/issues">Report a Bug</a>
</p>