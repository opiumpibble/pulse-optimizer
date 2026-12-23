# Pulse Optimizer

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Windows 10" />
  <img src="https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust" />
  <img src="https://img.shields.io/badge/UI-egui-blue?style=flat-square" alt="UI egui" />
  <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="License MIT" />
  <img src="https://img.shields.io/badge/CI-passing-brightgreen?style=flat-square&logo=githubactions" alt="CI Status" />
  <img src="https://img.shields.io/badge/Language-EN%20%7C%20ES-blue?style=flat-square" alt="Languages" />
</p>

<p align="center">
  <strong>A cleaner Windows. A faster workflow. Complete control.</strong><br />
  A lightweight system management and optimization tool built with Rust.
  <br /><br />
  <strong>Un Windows más limpio. Un flujo de trabajo más rápido. Control total.</strong><br />
  Una herramienta ligera de gestión y optimización del sistema construida con Rust.
</p>

<p align="center">
  <a href="#overview">Overview</a> •
  <a href="#features">Features</a> •
  <a href="#installation">Installation</a> •
  <a href="#usage">Usage</a> •
  <a href="#safety">Safety</a> •
  <a href="#contributors">Contributors</a>
  <br />
  <a href="#visión-general">Visión General</a> •
  <a href="#características">Características</a> •
  <a href="#instalación">Instalación</a> •
  <a href="#uso">Uso</a> •
  <a href="#seguridad">Seguridad</a> •
  <a href="#colaboradores">Colaboradores</a>
</p>

---

## Overview / Visión General

**Pulse Optimizer** is a lightweight Windows optimization utility designed to simplify system maintenance, improve configuration management, and give users greater control over their PCs.

**Pulse Optimizer** es una utilidad ligera de optimización para Windows diseñada para simplificar el mantenimiento del sistema, mejorar la gestión de configuración y dar a los usuarios mayor control sobre sus PCs.

Built entirely with **Rust** and powered by **egui**, Pulse brings essential system management tools together in one modern, intuitive interface.

Construido completamente con **Rust** e impulsado por **egui**, Pulse reúne herramientas esenciales de gestión del sistema en una interfaz moderna e intuitiva.

Instead of relying on multiple utilities, Pulse provides a centralized environment for monitoring hardware, cleaning unnecessary files, managing startup applications, configuring network settings, and applying Windows tweaks.

En lugar de depender de múltiples utilidades, Pulse proporciona un entorno centralizado para monitorizar hardware, limpiar archivos innecesarios, gestionar aplicaciones de inicio, configurar ajustes de red y aplicar optimizaciones de Windows.

No unnecessary complexity. Just the tools you need.

Sin complejidad innecesaria. Solo las herramientas que necesitas.

---

## Features / Características

### System Monitoring / Monitorización del Sistema

Get a real-time overview of your hardware and system resources.

Obtén una vista en tiempo real de tu hardware y recursos del sistema.

- CPU utilization monitoring / Monitorización de uso de CPU
- RAM usage statistics / Estadísticas de uso de RAM
- GPU monitoring / Monitorización de GPU
- Disk activity monitoring / Monitorización de actividad de disco
- Live performance charts / Gráficos de rendimiento en vivo

### System Cleanup / Limpieza del Sistema

Free up unnecessary storage with eight dedicated cleanup categories.

Libera almacenamiento innecesario con ocho categorías dedicadas de limpieza.

- Temporary files / Archivos temporales
- Browser cache / Caché del navegador
- Shader cache / Caché de shaders
- Recycle Bin / Papelera de reciclaje
- Additional system cleanup categories / Categorías adicionales de limpieza del sistema
- Background scanning before cleanup / Escaneo en segundo plano antes de limpiar

### Windows Tweaks / Optimizaciones de Windows

Take control of Windows configuration with 14 reversible Registry tweaks.

Toma el control de la configuración de Windows con 14 optimizaciones reversibles del Registro.

Organized into four categories:

Organizadas en cuatro categorías:

- **Gaming:** Gaming-related system configuration / Configuración del sistema relacionada con gaming
- **Privacy:** Windows privacy and telemetry settings / Privacidad y telemetría de Windows
- **Interface:** Windows interface customization / Personalización de la interfaz de Windows
- **Network:** Network-related configuration / Configuración relacionada con red

Automatic Registry backups help preserve the original configuration before applying changes.

Las copias de seguridad automáticas del Registro ayudan a preservar la configuración original antes de aplicar cambios.

### Power Management / Gestión de Energía

Manage Windows power plans directly from Pulse.

Gestiona los planes de energía de Windows directamente desde Pulse.

| Power Plan / Plan de Energía | Description / Descripción |
|---|---|
| Power Saver / Ahorro de Energía | Prioritizes energy efficiency / Prioriza la eficiencia energética |
| Balanced / Equilibrado | Balances performance and power consumption / Equilibra rendimiento y consumo |
| High Performance / Alto Rendimiento | Prioritizes system performance / Prioriza el rendimiento del sistema |
| Ultimate Performance / Rendimiento Máximo | Makes the Ultimate Performance plan available when supported / Habilita el plan Rendimiento Máximo cuando está soportado |

### Startup Manager / Gestor de Inicio

Manage applications that launch automatically with Windows.

Gestiona las aplicaciones que se inician automáticamente con Windows.

- View startup entries / Ver entradas de inicio
- Enable or disable startup applications / Habilitar o deshabilitar aplicaciones de inicio
- Manage startup states through Windows StartupApproved / Gestionar estados de inicio mediante StartupApproved de Windows
- Similar functionality to Windows Task Manager / Funcionalidad similar al Administrador de Tareas de Windows

### Process Manager / Gestor de Procesos

Inspect and manage currently running processes.

Inspecciona y gestiona los procesos en ejecución.

- View running processes / Ver procesos en ejecución
- Sortable process table / Tabla de procesos ordenable
- Terminate processes / Terminar procesos
- Confirmation before terminating a process / Confirmación antes de terminar un proceso

### Network & DNS / Red y DNS

Configure DNS providers and benchmark their latency.

Configura proveedores DNS y mide su latencia.

Available DNS presets / Presets DNS disponibles:

| Provider / Proveedor | Primary DNS / DNS Primario | Secondary DNS / DNS Secundario |
|---|---|---|
| Cloudflare | `1.1.1.1` | `1.0.0.1` |
| Google | `8.8.8.8` | `8.8.4.4` |
| Quad9 | `9.9.9.9` | `149.112.112.112` |
| OpenDNS | `208.67.222.222` | `208.67.220.220` |

Additional functionality / Funcionalidad adicional:
- DNS configuration / Configuración DNS
- Latency benchmarking / Benchmark de latencia
- Network adapter management / Gestión de adaptadores de red

### Modern User Interface / Interfaz de Usuario Moderna

Designed to be simple, clean, and easy to navigate.

Diseñada para ser simple, limpia y fácil de navegar.

- Modern dark navy theme / Tema oscuro navy moderno
- Custom vector icons / Iconos vectoriales personalizados
- Lightweight egui interface / Interfaz egui ligera
- English and Spanish localization / Localización en inglés y español
- Persistent application settings / Configuración persistente de la aplicación

---

## Installation / Instalación

### Download / Descarga

Download the latest available executable from the repository's [Releases](https://github.com/opiumpibble/pulse-optimizer/releases) page.

Descarga el ejecutable más reciente desde la página de [Releases](https://github.com/opiumpibble/pulse-optimizer/releases) del repositorio.

If no release is available, build Pulse from source.

Si no hay releases disponibles, compila Pulse desde el código fuente.

### Build from Source / Compilar desde el Código Fuente

**Requirements / Requisitos:**
- Windows 10
- Rust and Cargo installed / Rust y Cargo instalados
- Internet connection for downloading dependencies / Conexión a internet para descargar dependencias

Clone the repository / Clona el repositorio:

```bash
git clone https://github.com/opiumpibble/pulse-optimizer.git
cd pulse-optimizer
```

Build the optimized executable / Compila el ejecutable optimizado:

```bash
cargo build --release
```

Your executable will be located at / Tu ejecutable estará en:

```text
target/release/pulse-optimizer.exe
```

The release binary is approximately 8 MB. / El binario release es de aproximadamente 8 MB.

---

## Usage / Uso

Launch Pulse normally / Inicia Pulse normalmente:

```bash
pulse-optimizer.exe
```

### Command Line Arguments / Argumentos de Línea de Comandos

Pulse supports command-line arguments to navigate directly to specific sections.

Pulse soporta argumentos de línea de comandos para navegar directamente a secciones específicas.

| Argument / Argumento | Destination / Destino |
|---|---|
| `--page dashboard` | System Overview / Visión General del Sistema |
| `--page cleanup` | File Cleanup / Limpieza de Archivos |
| `--page optimize` | Windows Optimization / Optimización de Windows |
| `--page startup` | Startup Manager / Gestor de Inicio |
| `--page processes` | Process Manager / Gestor de Procesos |
| `--page network` | Network & DNS / Red y DNS |
| `--page settings` | Application Settings / Configuración de la Aplicación |

Example / Ejemplo:

```bash
pulse-optimizer.exe --page dashboard
```

Spanish aliases are also supported through `--pagina`. / Los aliases en español también son soportados mediante `--pagina`.

### Diagnostic Mode / Modo Diagnóstico

Run system diagnostics without applying configuration changes:

Ejecuta diagnósticos del sistema sin aplicar cambios de configuración:

```bash
pulse-optimizer.exe --diagnostic
```

Spanish alias / Alias en español:

```bash
pulse-optimizer.exe --diagnostico
```

### Help / Ayuda

Display available command-line options / Muestra las opciones de línea de comandos disponibles:

```bash
pulse-optimizer.exe --help
```

---

## Administrator Permissions / Permisos de Administrador

Some operations require elevated Windows privileges through UAC.

Algunas operaciones requieren privilegios elevados de Windows mediante UAC.

Administrator access is required for certain operations, including:

El acceso de administrador es requerido para ciertas operaciones, incluyendo:

- Hardware-Accelerated GPU Scheduling (HAGS) configuration / Configuración de HAGS
- Windows telemetry settings / Configuración de telemetría de Windows
- TCP configuration / Configuración TCP
- System power plan management / Gestión de planes de energía del sistema
- Network adapter DNS changes / Cambios de DNS en adaptadores de red
- System-wide startup entries / Entradas de inicio a nivel de sistema
- Windows temporary file cleanup / Limpieza de archivos temporales de Windows

When elevated permissions are needed, Pulse displays a notification with an option to restart as Administrator.

Cuando se necesitan permisos elevados, Pulse muestra una notificación con opción a reiniciar como Administrador.

Features that do not require elevated permissions remain available without administrator access.

Las funciones que no requieren permisos elevados permanecen disponibles sin acceso de administrador.

---

## Safety / Seguridad

Pulse is designed to give users control over their system configuration.

Pulse está diseñado para dar a los usuarios control sobre la configuración de su sistema.

Important considerations / Consideraciones importantes:

- Registry tweaks are reversible / Las optimizaciones del Registro son reversibles
- Automatic Registry backups are created before applying tweaks / Se crean copias de seguridad automáticas del Registro antes de aplicar optimizaciones
- Cleanup operations are organized into separate categories / Las operaciones de limpieza están organizadas en categorías separadas
- Process termination requires confirmation / La terminación de procesos requiere confirmación
- Diagnostic mode is read-only / El modo diagnóstico es de solo lectura

**Disclaimer / Descargo de responsabilidad:** Windows optimization results depend on hardware, drivers, operating system configuration, and background applications. Pulse does not guarantee specific FPS increases, lower latency, or measurable performance improvements.

**Descargo de responsabilidad:** Los resultados de la optimización de Windows dependen del hardware, controladores, configuración del sistema operativo y aplicaciones en segundo plano. Pulse no garantiza aumentos específicos de FPS, menor latencia ni mejoras de rendimiento medibles.

Always review system changes before applying them. / Siempre revisa los cambios del sistema antes de aplicarlos.

---

## Technical Details / Detalles Técnicos

| Component / Componente | Technology / Tecnología |
|---|---|
| Programming Language / Lenguaje de Programación | Rust |
| GUI Framework / Framework GUI | egui |
| System Configuration / Configuración del Sistema | Windows Registry |
| Operating System / Sistema Operativo | Windows 10 |
| Tested Windows Build / Build de Windows Probado | 19045 |
| Localization / Localización | English / Spanish (EN / ES) |
| License / Licencia | MIT |

---

## License / Licencia

Pulse Optimizer is distributed under the **MIT License**.

Pulse Optimizer se distribuye bajo la **Licencia MIT**.

See the [LICENSE](LICENSE) file for details. / Consulta el archivo [LICENSE](LICENSE) para más detalles.

---

## Contributors / Colaboradores

<p align="center">
  <a href="https://github.com/opiumpibble">
    <img src="https://avatars.githubusercontent.com/u/372625603?v=4" width="80" height="80" style="border-radius: 50%;" alt="opiumpibble" />
  </a>
  <br />
  <strong>opiumpibble</strong> (Lekins) — Creator & Maintainer / Creador y Mantenedor<br />
  <sub>Argentina 🇦🇷 • Discord: lowkeyopium</sub>
</p>

---

<p align="center">
  <br />
  <strong>PULSE OPTIMIZER</strong><br />
  <sub>Built with Rust. Designed for control.</sub><br />
  <sub>Construido con Rust. Diseñado para el control.</sub><br /><br />
  <a href="https://github.com/opiumpibble/pulse-optimizer">View Repository / Ver Repositorio</a> ·
  <a href="https://github.com/opiumpibble/pulse-optimizer/issues">Report a Bug / Reportar un Error</a>
</p>