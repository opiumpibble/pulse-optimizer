//! Pulse Optimizer: PC optimizer for Windows 10 with modern GUI, written in Rust.
//!
//! Usage:
//!   pulse-optimizer               Opens the graphical interface.
//!   pulse-optimizer --diagnostic  Runs a read-only check and shows the result.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod cleanup;
mod format;
mod gaming;
mod i18n;
mod monitor;
mod netops;
mod power;
mod services;
mod settings;
mod startup;
mod theme;
mod tweaks;
mod ui;
mod widgets;
mod win;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    if args
        .iter()
        .any(|a| a == "--diagnostico" || a == "--diagnostic")
    {
        run_diagnostics();
        return Ok(());
    }
    let initial_page = parse_page_arg(&args);

    let settings = settings::Settings::load();
    // Use the user's saved language preference (defaults to English).
    i18n::init_language(settings.language);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Pulse Optimizer")
            .with_app_id("PulseOptimizer")
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size([1040.0, 700.0])
            // Barra de título propia (sin decoración nativa de Windows).
            .with_decorations(false)
            .with_icon(std::sync::Arc::new(theme::app_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "Pulse Optimizer",
        options,
        Box::new(move |cc| {
            Ok(Box::new(ui::App::new(cc, settings, initial_page)) as Box<dyn eframe::App>)
        }),
    )
}

/// Optional initial page: `--page dashboard|cleanup|optimize|startup|processes|network|settings`.
fn parse_page_arg(args: &[String]) -> ui::Page {
    let mut value: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--pagina" || args[i] == "--page" {
            if let Some(v) = args.get(i + 1) {
                value = Some(v.clone());
            }
        } else if let Some(v) = args[i]
            .strip_prefix("--pagina=")
            .or_else(|| args[i].strip_prefix("--page="))
        {
            value = Some(v.to_string());
        }
        i += 1;
    }
    match value.unwrap_or_default().to_lowercase().as_str() {
        "limpieza" | "cleanup" => ui::Page::Cleanup,
        "optimizacion" | "optimización" | "optimize" => ui::Page::Optimize,
        "inicio" | "startup" => ui::Page::Startup,
        "procesos" | "processes" => ui::Page::Processes,
        "red" | "network" => ui::Page::Network,
        "ajustes" | "settings" => ui::Page::Settings,
        "juego" | "juegos" | "gaming" => ui::Page::Gaming,
        _ => ui::Page::Dashboard,
    }
}

/// Read-only check of all modules (no changes or cleaning applied).
fn run_diagnostics() {
    println!("== Pulse Optimizer · read-only diagnostics ==");
    println!("Administrator: {}", win::is_admin());
    let s = settings::Settings::load();
    println!("Settings: accent={} refresh={}s", s.accent, s.refresh_secs);

    let monitor = monitor::Monitor::new();
    println!(
        "System: {} | {} {} | kernel {}",
        monitor.host_name, monitor.os_name, monitor.os_version, monitor.kernel_version
    );
    println!(
        "CPU: {} | {} threads / {} physical | {} MHz | usage {:.1}%",
        monitor.cpu_brand,
        monitor.cores_logical,
        monitor.cores_physical,
        monitor.cpu_freq_mhz,
        monitor.cpu_usage
    );
    println!(
        "RAM: {} used of {} ({}%) · available {} · swap {} / {}",
        format::format_bytes(monitor.ram_used),
        format::format_bytes(monitor.ram_total),
        format::dec1(monitor.ram_percent()),
        format::format_bytes(monitor.ram_available),
        format::format_bytes(monitor.swap_used),
        format::format_bytes(monitor.swap_total)
    );
    match &monitor.gpu {
        Some(g) => println!(
            "GPU: {} | usage {:?} | VRAM {:?}/{:?}",
            g.name, g.usage, g.used_mem, g.total_mem
        ),
        None => println!("GPU: not detected"),
    }
    for d in &monitor.drives {
        println!(
            "Drive: {} ({}) {} | {} free of {}",
            d.mount,
            d.fs,
            d.name,
            format::format_bytes(d.free),
            format::format_bytes(d.total)
        );
    }
    println!(
        "Network: {} received / {} sent · {} processes",
        format::format_bytes(monitor.net_down_total),
        format::format_bytes(monitor.net_up_total),
        monitor.processes.len()
    );
    for (i, p) in monitor.processes.iter().take(5).enumerate() {
        println!(
            "  #{} {} (PID {}) CPU {:.1}% · {}",
            i + 1,
            p.name,
            p.pid,
            p.cpu,
            format::format_bytes(p.mem)
        );
    }

    let (plan, kind) = power::active_plan();
    println!("Active power plan: {} ({:?})", plan, kind);

    let backup = match crate::backup::BackupStore::load() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Warning: could not load backups: {e}");
            crate::backup::BackupStore::default()
        }
    };
    println!("Backups stored: {}", backup.entries.len());
    println!("Tweaks ({}):", tweaks::all_tweaks().len());
    for t in tweaks::all_tweaks() {
        println!(
            "  [{}] {} · {} · admin={} · risk={} · changes={}",
            tweaks::status(t).label(),
            t.id,
            t.name,
            t.admin,
            t.risk.label(),
            t.resolved_changes().len()
        );
    }
    for p in tweaks::PROFILES.iter() {
        println!("  Profile {}: {}", p.name, p.tweak_ids.join(", "));
    }

    let entries = startup::load_entries();
    let enabled = entries.iter().filter(|e| e.enabled).count();
    println!("Startup programs: {} ({enabled} enabled)", entries.len());
    for e in entries.iter().take(8) {
        println!(
            "  [{}] {} · {} · admin={}",
            if e.enabled { "on" } else { "off" },
            e.name,
            e.source,
            e.requires_admin
        );
    }

    println!("Cleanup analysis (read-only):");
    let mut total_bytes = 0u64;
    let mut total_files = 0u64;
    for def in cleanup::definitions() {
        let res = cleanup::scan(def.id, &mut |_, _| {});
        total_bytes += res.bytes;
        total_files += res.files;
        println!(
            "  {} · {} files · {} · admin={} {}",
            def.name,
            res.files,
            format::format_bytes(res.bytes),
            def.needs_admin,
            res.error.unwrap_or_default()
        );
    }
    println!(
        "  TOTAL: {} files · {}",
        total_files,
        format::format_bytes(total_bytes)
    );

    match netops::list_adapters() {
        Ok(list) => {
            println!("Physical adapters connected: {}", list.len());
            for a in list {
                println!(
                    "  {} · {} · ifIndex {} · IPv4 {} · DNS {} · DNS6 {}",
                    a.name, a.desc, a.if_index, a.ipv4, a.dns4, a.dns6
                );
            }
        }
        Err(e) => println!("Adapters: error: {e}"),
    }
    match win::recycle_bin_info() {
        Ok((b, n)) => println!("Recycle Bin: {} items · {}", n, format::format_bytes(b)),
        Err(e) => println!("Recycle Bin: {e}"),
    }
    println!("== diagnostics completed ==");
}
