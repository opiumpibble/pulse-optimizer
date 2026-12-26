//! Pulse Optimizer: state, navigation, background channels and modals.

mod p_cleanup;
mod p_dashboard;
mod p_gaming;
mod p_network;
mod p_optimize;
mod p_processes;
mod p_services;
mod p_settings;
mod p_startup;

use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::CreationContext;
use egui::{
    vec2, Align, Align2, Color32, Context, CornerRadius, Frame, Id, Key, Layout, Margin,
    Modifiers, Order, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, ViewportCommand,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use sysinfo::System;

use crate::backup::BackupStore;
use crate::cleanup::{self, CatDef, CleanupId, CleanupMsg};
use crate::format::{format_bytes, format_unix_date};
use crate::gaming::{detect_game_process, GameProfile, Gaming};
use crate::i18n::{tr, Language, Tr};
use crate::monitor::{Monitor, ProcInfo};
use crate::netops::{self, AdapterInfo, BenchResult};
use crate::power::{self, PowerKind};
use crate::settings::Settings;
use crate::startup::{self, StartupEntry};
use crate::theme::{self, font_bold, font_reg, font_semi, mix, with_alpha, Palette, ACCENTS};
use crate::tweaks::{self, Category, ProfileOutcome, TweakStatus};
use crate::widgets::{self, paint_icon, BtnKind, Icon};
use crate::win;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Dashboard,
    Cleanup,
    Optimize,
    Startup,
    Processes,
    Network,
    Gaming,
    Services,
    Settings,
}

/// Sidebar width (shared with title bar).
const SIDEBAR_WIDTH: f32 = 232.0;
/// Height of the custom title bar.
const TITLE_BAR_HEIGHT: f32 = 48.0;

const NAV: [(Page, Tr, Icon); 9] = [
    (Page::Dashboard, Tr::NavDashboard, Icon::Grid),
    (Page::Cleanup, Tr::NavCleanup, Icon::Sparkles),
    (Page::Optimize, Tr::NavOptimize, Icon::Bolt),
    (Page::Gaming, Tr::NavGaming, Icon::Gamepad),
    (Page::Services, Tr::NavServices, Icon::Shield),
    (Page::Startup, Tr::NavStartup, Icon::Power),
    (Page::Processes, Tr::NavProcesses, Icon::Cpu),
    (Page::Network, Tr::NavNetwork, Icon::Globe),
    (Page::Settings, Tr::NavSettings, Icon::Gear),
];

// ---------------------------------------------------------------------------
// Estado de limpieza
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CatStatus {
    Idle,
    Scanning,
    Ready,
    Cleaning,
}

pub struct CatState {
    pub def: CatDef,
    pub status: CatStatus,
    pub files: u64,
    pub bytes: u64,
    pub skipped: u64,
    pub sel: bool,
    pub live_files: u64,
    pub live_bytes: u64,
    pub live_skipped: u64,
}

impl CatState {
    fn new(def: CatDef) -> Self {
        Self {
            def,
            status: CatStatus::Idle,
            files: 0,
            bytes: 0,
            skipped: 0,
            sel: false,
            live_files: 0,
            live_bytes: 0,
            live_skipped: 0,
        }
    }
}

pub struct CleanupUi {
    pub cats: Vec<CatState>,
    pub scan_started: bool,
    pub scanning: bool,
    pub cleaning: bool,
    pub session_files: u64,
    pub session_bytes: u64,
    pub session_skipped: u64,
    pub session_errors: Vec<String>,
    pub clean_ids: Vec<CleanupId>,
    pub clean_target_bytes: u64,
    pub clean_target_files: u64,
}

// ---------------------------------------------------------------------------
// Avisos, confirmaciones y otros estados
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Info,
    Error,
    Warn,
}

struct Toast {
    text: String,
    kind: ToastKind,
    born: Instant,
}

pub enum ConfirmAction {
    CleanSelection,
    ApplyProfile(&'static str),
    RestoreAllTweaks,
    RestoreBackups,
    KillProcess { pid: u32, name: String },
}

pub struct Confirm {
    pub title: String,
    pub message: String,
    pub confirm_label: String,
    pub danger: bool,
    pub action: ConfirmAction,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProcSort {
    Name,
    Cpu,
    Mem,
}

pub enum NetOp {
    Dns {
        result: Result<(), String>,
        adapters: Option<Vec<AdapterInfo>>,
    },
    Load(Result<Vec<AdapterInfo>, String>),
}

// ---------------------------------------------------------------------------
// Application
// ---------------------------------------------------------------------------

pub struct App {
    pub page: Page,
    pub p: Palette,
    pub accent_idx: usize,
    pub settings: Settings,
    pub is_admin: bool,

    pub monitor: Monitor,
    pub backup: BackupStore,
    pub pending_page: Option<Page>,

    // Navigation history (title bar: back / forward / history)
    history: Vec<Page>,
    history_idx: usize,
    history_open: bool,

    toast: Option<Toast>,
    confirm: Option<Confirm>,

    // Resumen
    pub ram_rx: Option<Receiver<(usize, u64)>>,

    // Limpieza
    pub cu: CleanupUi,
    cleanup_tx: Sender<CleanupMsg>,
    cleanup_rx: Receiver<CleanupMsg>,

    // Optimization
    pub tweak_status: Vec<(&'static str, TweakStatus)>,
    pub tweak_cat: Option<Category>,
    pub active_plan: String,
    pub active_plan_kind: Option<PowerKind>,
    pub last_tweak_refresh: Option<Instant>,

    // Inicio
    pub startup_entries: Vec<StartupEntry>,
    pub startup_loaded: bool,
    pub startup_search: String,

    // Procesos
    pub proc_search: String,
    pub proc_sort: ProcSort,
    pub proc_asc: bool,

    // Juego / Modo Juego
    pub gaming: Gaming,
    pub gaming_last_poll: Instant,
    /// Path of .exe selected in the file picker (pending to add).
    pub gaming_pick_exe: Option<String>,
    /// ID of the profile being edited (modal).
    pub gaming_edit_id: Option<String>,
    /// Copy of the profile being edited (to discard changes if canceled).
    pub gaming_edit_draft: Option<GameProfile>,

    // Red
    pub adapters: Vec<AdapterInfo>,
    pub adapters_loaded: bool,
    pub net_rx: Option<Receiver<NetOp>>,
    pub net_busy: Option<String>,
    pub bench: Option<Vec<BenchResult>>,
    pub bench_rx: Option<Receiver<Vec<BenchResult>>>,
    pub ping_bench: Option<Vec<BenchResult>>,
    pub ping_bench_rx: Option<Receiver<Vec<BenchResult>>>,

    // Servicios
    pub services_filter: String,

    // Apariencia
    pub appearance_style: usize,
}

impl App {
    pub fn new(cc: &CreationContext<'_>, settings: Settings, start: Page) -> Self {
        let ctx = &cc.egui_ctx;
        theme::setup_fonts(ctx);
        let accent_idx = settings.accent % ACCENTS.len();
        let appearance_style = settings.appearance_style;
        let p = if appearance_style == 1 {
            Palette::new_amoled(accent_idx)
        } else {
            Palette::new(accent_idx)
        };
        theme::apply_style(ctx, &p);

        if let Ok(handle) = cc.window_handle() {
            if let RawWindowHandle::Win32(h) = handle.as_raw() {
                win::set_dark_titlebar(h.hwnd.get());
            }
        }

        let monitor = Monitor::new();
        let backup = match BackupStore::load() {
            Ok(b) => b,
            Err(e) => {
                eprintln!("Warning: could not load backups: {e}");
                BackupStore::default()
            }
        };
        let (cleanup_tx, cleanup_rx) = mpsc::channel();
        let cats = cleanup::definitions()
            .into_iter()
            .map(CatState::new)
            .collect();

        let mut app = Self {
            page: start,
            p,
            accent_idx,
            settings,
            is_admin: win::is_admin(),
            monitor,
            backup,
            pending_page: None,
            history: vec![start],
            history_idx: 0,
            history_open: false,
            toast: None,
            confirm: None,
            ram_rx: None,
            cu: CleanupUi {
                cats,
                scan_started: false,
                scanning: false,
                cleaning: false,
                session_files: 0,
                session_bytes: 0,
                session_skipped: 0,
                session_errors: Vec::new(),
                clean_ids: Vec::new(),
                clean_target_bytes: 0,
                clean_target_files: 0,
            },
            cleanup_tx,
            cleanup_rx,
            tweak_status: Vec::new(),
            tweak_cat: None,
            active_plan: "Windows Power Plan".to_string(),
            active_plan_kind: None,
            last_tweak_refresh: None,
            startup_entries: Vec::new(),
            startup_loaded: false,
            startup_search: String::new(),
            proc_search: String::new(),
            proc_sort: ProcSort::Cpu,
            proc_asc: false,
            gaming: Gaming::load(),
            gaming_last_poll: Instant::now(),
            gaming_pick_exe: None,
            gaming_edit_id: None,
            gaming_edit_draft: None,
            adapters: Vec::new(),
            adapters_loaded: false,
            net_rx: None,
            net_busy: None,
            bench: None,
            bench_rx: None,
            ping_bench: None,
            ping_bench_rx: None,
            services_filter: "All".to_string(),
            appearance_style,
        };
        app.spawn_load_adapters(ctx);
        app
    }

    // -----------------------------------------------------------------------
    // Avisos
    // -----------------------------------------------------------------------

    pub fn toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        self.toast = Some(Toast {
            text: text.into(),
            kind,
            born: Instant::now(),
        });
    }

    fn toast_color(&self, kind: ToastKind) -> Color32 {
        match kind {
            ToastKind::Success => self.p.green,
            ToastKind::Info => self.p.accent,
            ToastKind::Error => self.p.red,
            ToastKind::Warn => self.p.amber,
        }
    }

    fn toast_icon(kind: ToastKind) -> Icon {
        match kind {
            ToastKind::Success => Icon::Check,
            ToastKind::Info => Icon::Info,
            ToastKind::Error => Icon::Close,
            ToastKind::Warn => Icon::Warn,
        }
    }

    fn draw_toast(&mut self, ctx: &Context) {
        let Some(t) = &self.toast else { return };
        let elapsed = t.born.elapsed();
        let life = Duration::from_secs_f32(if t.kind == ToastKind::Error { 6.0 } else { 4.5 });
        if elapsed >= life {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(life - elapsed);
        let color = self.toast_color(t.kind);
        let p = self.p;
        let text = t.text.clone();
        let kind = t.kind;
        let progress = (elapsed.as_secs_f32() / life.as_secs_f32()).clamp(0.0, 1.0);
        egui::Area::new(Id::new("pulse_toast"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-20.0, -20.0))
            .interactable(false)
            .show(ctx, |ui| {
                let fade = ((1.0 - progress) * 8.0).clamp(0.0, 1.0);
                let a =
                    |c: Color32, alpha: f32| with_alpha(c, (alpha.clamp(0.0, 1.0) * 255.0) as u8);
                Frame::new()
                    .fill(a(p.card, fade))
                    .stroke(Stroke::new(1.0, a(p.border_strong, fade)))
                    .corner_radius(8)
                    .inner_margin(Margin::symmetric(12, 9))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 20,
                        spread: 0,
                        color: Color32::from_black_alpha(90),
                    })
                    .show(ui, |ui| {
                        ui.set_max_width(430.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 9.0;
                            let (irect, _) =
                                ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                            let painter = ui.painter_at(irect);
                            paint_icon(
                                &painter,
                                irect.shrink(2.0),
                                Self::toast_icon(kind),
                                a(color, fade),
                                1.25,
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(text)
                                        .font(font_semi(13.0))
                                        .color(a(p.text, fade)),
                                )
                                .wrap(),
                            );
                        });
                    });
            });
    }

    // -----------------------------------------------------------------------
    // Confirmaciones
    // -----------------------------------------------------------------------

    pub fn ask(&mut self, confirm: Confirm) {
        self.confirm = Some(confirm);
    }

    fn draw_confirm(&mut self, ctx: &Context) {
        let Some(c) = &self.confirm else { return };
        let p = self.p;
        let title = c.title.clone();
        let message = c.message.clone();
        let confirm_label = c.confirm_label.clone();
        let danger = c.danger;
        let icon = if danger { Icon::Warn } else { Icon::Info };
        let accent = if danger { p.amber } else { p.accent };
        let mut decision: Option<bool> = None;
        let modal = egui::Modal::new(Id::new("pulse_confirm"))
            .backdrop_color(Color32::from_black_alpha(165))
            .frame(
                Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.border_strong))
                    .corner_radius(10)
                    .inner_margin(Margin::same(20))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 12],
                        blur: 36,
                        spread: 0,
                        color: Color32::from_black_alpha(140),
                    }),
            )
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                ui.horizontal(|ui| {
                    let (irect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                    let painter = ui.painter_at(irect);
                    painter.rect_filled(irect, CornerRadius::same(7), with_alpha(accent, 22));
                    paint_icon(&painter, irect.shrink(8.0), icon, accent, 1.1);
                    ui.add_space(2.0);
                    ui.label(RichText::new(&title).font(font_semi(15.5)).color(p.text));
                });
                ui.label(RichText::new(&message).font(font_reg(13.0)).color(p.text_2));
                ui.add_space(4.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let kind = if danger {
                        BtnKind::Danger
                    } else {
                        BtnKind::Primary
                    };
                    if widgets::button(ui, &p, &confirm_label, None, kind, true).clicked() {
                        decision = Some(true);
                    }
                    if widgets::button(ui, &p, tr(Tr::Cancel), None, BtnKind::Secondary, true)
                        .clicked()
                    {
                        decision = Some(false);
                    }
                });
            });
        let esc = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        if modal.should_close() || modal.backdrop_response.clicked() || esc {
            decision = Some(false);
        }
        if let Some(ok) = decision {
            let c = self.confirm.take().unwrap();
            if ok {
                self.run_confirm(c.action, ctx);
            }
        }
    }

    fn run_confirm(&mut self, action: ConfirmAction, ctx: &Context) {
        match action {
            ConfirmAction::CleanSelection => self.start_clean(ctx),
            ConfirmAction::ApplyProfile(id) => self.apply_profile(id),
            ConfirmAction::RestoreAllTweaks => self.restore_all_tweaks(),
            ConfirmAction::RestoreBackups => {
                if self.backup.entries.is_empty() {
                    self.toast(tr(Tr::DataBackups), ToastKind::Info);
                } else {
                    let (restored, failed) = self.backup.restore_all();
                    self.mark_tweaks_dirty();
                    if failed > 0 {
                        self.toast(
                            format!(
                                "{} {}. {} {} ({}).",
                                tr(Tr::FilesFound),
                                restored,
                                tr(Tr::CategorySkipped),
                                failed,
                                tr(Tr::AdminRequired)
                            ),
                            ToastKind::Warn,
                        );
                    } else {
                        self.toast(
                            format!("{} ({})", tr(Tr::CleanupComplete), restored),
                            ToastKind::Success,
                        );
                    }
                }
            }
            ConfirmAction::KillProcess { pid, name } => {
                if self.monitor.kill_process(pid) {
                    self.toast(
                        format!("{} {} (PID {})", tr(Tr::KillConfirmTitle), name, pid),
                        ToastKind::Success,
                    );
                } else {
                    self.toast(
                        format!(
                            "{} {}. {}",
                            tr(Tr::KillConfirmTitle),
                            name,
                            tr(Tr::AdminNeeded)
                        ),
                        ToastKind::Error,
                    );
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Navigation and page state
    // -----------------------------------------------------------------------

    fn go_to(&mut self, page: Page, ctx: &Context) {
        if self.page == page {
            return;
        }
        self.page = page;
        match page {
            Page::Cleanup => {
                if !self.cu.scan_started {
                    self.start_scan(ctx);
                }
            }
            Page::Optimize => self.refresh_optimize(),
            Page::Startup => self.ensure_startup(),
            Page::Gaming => self.ensure_gaming(),
            Page::Services => {}
            Page::Network => self.ensure_adapters(ctx),
            _ => {}
        }
    }

    /// User-initiated navigation: registered in history.
    fn navigate(&mut self, page: Page, ctx: &Context) {
        self.history_open = false;
        if self.page == page {
            return;
        }
        self.history.truncate(self.history_idx + 1);
        self.history.push(page);
        if self.history.len() > 24 {
            self.history.remove(0);
        }
        self.history_idx = self.history.len() - 1;
        self.go_to(page, ctx);
    }

    fn nav_back(&mut self, ctx: &Context) {
        if self.history_idx > 0 {
            self.history_idx -= 1;
            let page = self.history[self.history_idx];
            self.history_open = false;
            self.go_to(page, ctx);
        }
    }

    fn nav_forward(&mut self, ctx: &Context) {
        if self.history_idx + 1 < self.history.len() {
            self.history_idx += 1;
            let page = self.history[self.history_idx];
            self.history_open = false;
            self.go_to(page, ctx);
        }
    }

    fn jump_history(&mut self, idx: usize, ctx: &Context) {
        if idx < self.history.len() && idx != self.history_idx {
            self.history_idx = idx;
            let page = self.history[idx];
            self.history_open = false;
            self.go_to(page, ctx);
        }
    }

    pub fn ensure_startup(&mut self) {
        if !self.startup_loaded {
            self.startup_entries = startup::load_entries();
            self.startup_loaded = true;
        }
    }

    pub fn ensure_gaming(&mut self) {
        // Gaming::load() already runs in App::new (includes orphaned boost recovery).
    }

    pub fn mark_tweaks_dirty(&mut self) {
        self.last_tweak_refresh = None;
    }

    pub fn refresh_optimize(&mut self) {
        self.tweak_status = tweaks::all_tweaks()
            .iter()
            .map(|t| (t.id, tweaks::status(t)))
            .collect();
        self.refresh_power();
        self.last_tweak_refresh = Some(Instant::now());
    }

    fn refresh_power(&mut self) {
        let (name, kind) = power::active_plan();
        self.active_plan = name;
        self.active_plan_kind = kind;
    }

    pub fn status_of(&self, id: &str) -> TweakStatus {
        self.tweak_status
            .iter()
            .find(|(tid, _)| *tid == id)
            .map(|(_, s)| *s)
            .unwrap_or(TweakStatus::Inactive)
    }

    pub fn toggle_tweak(&mut self, id: &str) {
        let Some(t) = tweaks::find_tweak(id) else {
            return;
        };
        let st = tweaks::status(t);
        let result = if st == TweakStatus::Inactive {
            // Use apply_tunsafe for conflict detection before applying.
            tweaks::apply_tunsafe(id, &mut self.backup)
                .map(|_| format!("{} {}", tr(Tr::OptimizeTitle), t.name))
        } else {
            tweaks::revert_tweak(id, &mut self.backup)
                .map(|_| format!("{} {}", tr(Tr::RestoreAll), t.name))
        };
        match result {
            Ok(msg) => self.toast(msg, ToastKind::Success),
            Err(e) => self.toast(e, ToastKind::Error),
        }
        self.refresh_optimize();
    }

    pub fn apply_profile(&mut self, id: &str) {
        let Some(profile) = tweaks::PROFILES.iter().find(|p| p.id == id) else {
            return;
        };
        let name = profile.name;
        let ProfileOutcome {
            applied,
            already_active,
            admin_needed,
            failed,
        } = tweaks::apply_profile(id, &mut self.backup);
        let mut msg = if applied > 0 {
            format!("{name}: {applied} {}", tr(Tr::Applied))
        } else {
            format!("{name}: {}", tr(Tr::StatusInactive))
        };
        if already_active > 0 {
            msg.push_str(&format!(", {already_active} {}", tr(Tr::Applied)));
        }
        if !admin_needed.is_empty() {
            msg.push_str(&format!(", {} {}", admin_needed.len(), tr(Tr::AdminNeeded)));
        }
        if !failed.is_empty() {
            msg.push_str(&format!(
                ", {} {} ({})",
                failed.len(),
                tr(Tr::StatusPartial),
                failed[0]
            ));
        }
        let kind = if !failed.is_empty() || (applied == 0 && !admin_needed.is_empty()) {
            ToastKind::Warn
        } else {
            ToastKind::Success
        };
        self.toast(msg, kind);
        self.refresh_optimize();
    }

    pub fn restore_all_tweaks(&mut self) {
        let mut restored = 0usize;
        let mut skipped_admin = 0usize;
        let mut failed = 0usize;
        let mut first_err: Option<String> = None;
        for t in tweaks::all_tweaks() {
            if tweaks::status(t) == TweakStatus::Inactive {
                continue;
            }
            if t.admin && !win::is_admin() {
                skipped_admin += 1;
                continue;
            }
            match tweaks::revert_tweak(t.id, &mut self.backup) {
                Ok(_) => restored += 1,
                Err(e) => {
                    failed += 1;
                    if first_err.is_none() {
                        first_err = Some(e);
                    }
                }
            }
        }
        let mut msg = if restored > 0 {
            format!("{} {}", tr(Tr::RestoreAll), restored)
        } else if failed == 0 && skipped_admin == 0 {
            tr(Tr::NoFilesFound).to_string()
        } else {
            tr(Tr::Error).to_string()
        };
        if skipped_admin > 0 {
            msg.push_str(&format!(" · {skipped_admin} {}", tr(Tr::AdminNeeded)));
        }
        if let Some(e) = first_err {
            msg.push_str(&format!(" · {e}"));
        }
        let kind = if failed > 0 || (restored == 0 && skipped_admin > 0) {
            ToastKind::Warn
        } else {
            ToastKind::Success
        };
        self.toast(msg, kind);
        self.refresh_optimize();
    }

    pub fn set_power_plan(&mut self, kind: PowerKind) {
        match power::set_power_plan(kind) {
            Ok(_) => {
                self.refresh_power();
                self.toast(
                    format!(
                        "{}: {} ({})",
                        tr(Tr::PowerPlanTitle),
                        kind.label(),
                        self.active_plan
                    ),
                    ToastKind::Success,
                );
            }
            Err(e) => self.toast(format!("{} {}", tr(Tr::Error), e), ToastKind::Error),
        }
    }

    pub fn request_restore_tweaks(&mut self) {
        let active = tweaks::all_tweaks()
            .iter()
            .filter(|t| tweaks::status(t) != TweakStatus::Inactive)
            .count();
        if active == 0 {
            self.toast(tr(Tr::NoFilesFound), ToastKind::Info);
            return;
        }
        let msg = if self.is_admin {
            format!(
                "{} {} {} {}. {} {}.",
                tr(Tr::RestoreAll),
                active,
                tr(Tr::OptimizeTitle),
                tr(Tr::BackupCount),
                tr(Tr::RestoreAllConfirm),
                tr(Tr::RestoreAllConfirmAdmin)
            )
        } else {
            format!(
                "{} {} {} {}. {}.",
                tr(Tr::RestoreAll),
                active,
                tr(Tr::OptimizeTitle),
                tr(Tr::AdminNeeded),
                tr(Tr::RestoreAllConfirmAdmin)
            )
        };
        self.ask(Confirm {
            title: tr(Tr::RestoreAll).to_string(),
            message: msg,
            confirm_label: tr(Tr::RestoreAll).to_string(),
            danger: false,
            action: ConfirmAction::RestoreAllTweaks,
        });
    }

    // -----------------------------------------------------------------------
    // Cleanup: analysis and cleaning in background
    // -----------------------------------------------------------------------

    pub fn start_scan(&mut self, ctx: &Context) {
        if self.cu.scanning || self.cu.cleaning {
            return;
        }
        self.cu.scan_started = true;
        self.cu.scanning = true;
        for c in &mut self.cu.cats {
            c.live_files = 0;
            c.live_bytes = 0;
            c.live_skipped = 0;
        }
        let ids: Vec<CleanupId> = self.cu.cats.iter().map(|c| c.def.id).collect();
        cleanup::spawn_scan(ids, self.cleanup_tx.clone(), ctx.clone());
    }

    pub fn cleanable(&self, c: &CatState) -> bool {
        self.is_admin || !c.def.needs_admin
    }

    pub fn selected_clean_ids(&self) -> Vec<CleanupId> {
        self.cu
            .cats
            .iter()
            .filter(|c| c.sel && c.bytes > 0 && self.cleanable(c))
            .map(|c| c.def.id)
            .collect()
    }

    pub fn request_clean(&mut self) {
        if self.cu.scanning || self.cu.cleaning {
            return;
        }
        let ids = self.selected_clean_ids();
        if ids.is_empty() {
            self.toast(tr(Tr::CleanSelection), ToastKind::Info);
            return;
        }
        let mut total_bytes = 0u64;
        let mut total_files = 0u64;
        let mut lines: Vec<String> = Vec::new();
        for c in &self.cu.cats {
            if ids.contains(&c.def.id) {
                total_bytes += c.bytes;
                total_files += c.files;
                lines.push(format!("• {} ({})", c.def.name, format_bytes(c.bytes)));
            }
        }
        let mut list = lines.join("\n");
        if lines.len() > 6 {
            list = lines[..6].join("\n");
            list.push_str(&format!(
                "\n... {} {} {}",
                lines.len() - 6,
                tr(Tr::Categories),
                tr(Tr::More)
            ));
        }
        let message = format!(
            "{} {total_files} {} ({}). {}\n\n{list}",
            tr(Tr::FilesFound),
            tr(Tr::FilesDeleted),
            tr(Tr::CleanupComplete),
            format_bytes(total_bytes)
        );
        self.ask(Confirm {
            title: tr(Tr::CleanSelection).to_string(),
            message,
            confirm_label: tr(Tr::CleanSelection).to_string(),
            danger: true,
            action: ConfirmAction::CleanSelection,
        });
    }

    fn start_clean(&mut self, ctx: &Context) {
        let ids = self.selected_clean_ids();
        if ids.is_empty() || self.cu.cleaning {
            return;
        }
        self.cu.cleaning = true;
        self.cu.session_files = 0;
        self.cu.session_bytes = 0;
        self.cu.session_skipped = 0;
        self.cu.session_errors.clear();
        self.cu.clean_ids = ids.clone();
        self.cu.clean_target_bytes = self
            .cu
            .cats
            .iter()
            .filter(|c| ids.contains(&c.def.id))
            .map(|c| c.bytes)
            .sum();
        self.cu.clean_target_files = self
            .cu
            .cats
            .iter()
            .filter(|c| ids.contains(&c.def.id))
            .map(|c| c.files)
            .sum();
        // Restart counters for selected categories to show real progress.
        for c in &mut self.cu.cats {
            if ids.contains(&c.def.id) {
                c.files = 0;
                c.bytes = 0;
                c.skipped = 0;
                c.live_files = 0;
                c.live_bytes = 0;
                c.live_skipped = 0;
                c.sel = false;
            }
        }
        cleanup::spawn_clean(ids, self.cleanup_tx.clone(), ctx.clone());
    }

    fn handle_cleanup_msgs(&mut self, ctx: &Context) {
        while let Ok(msg) = self.cleanup_rx.try_recv() {
            match msg {
                CleanupMsg::ScanStarted(id) => {
                    if let Some(c) = self.cu.cats.iter_mut().find(|c| c.def.id == id) {
                        c.status = CatStatus::Scanning;
                        c.live_files = 0;
                        c.live_bytes = 0;
                    }
                }
                CleanupMsg::ScanProgress { id, files, bytes } => {
                    if let Some(c) = self.cu.cats.iter_mut().find(|c| c.def.id == id) {
                        c.live_files = files;
                        c.live_bytes = bytes;
                    }
                }
                CleanupMsg::ScanDone {
                    id,
                    files,
                    bytes,
                    error,
                } => {
                    let is_admin = self.is_admin;
                    if let Some(c) = self.cu.cats.iter_mut().find(|c| c.def.id == id) {
                        c.status = CatStatus::Ready;
                        c.files = files;
                        c.bytes = bytes;
                        c.skipped = 0;
                        c.sel = bytes > 0 && (is_admin || !c.def.needs_admin);
                    }
                    if let Some(e) = error {
                        self.toast(
                            format!("{} {}: {e}", tr(Tr::Error), cleanup::name_of(id)),
                            ToastKind::Error,
                        );
                    }
                }
                CleanupMsg::CleanStarted(ids) => {
                    for id in ids {
                        if let Some(c) = self.cu.cats.iter_mut().find(|c| c.def.id == id) {
                            c.status = CatStatus::Cleaning;
                            c.live_files = 0;
                            c.live_bytes = 0;
                            c.live_skipped = 0;
                        }
                    }
                }
                CleanupMsg::CleanProgress {
                    id,
                    files,
                    bytes,
                    skipped,
                } => {
                    if let Some(c) = self.cu.cats.iter_mut().find(|c| c.def.id == id) {
                        c.live_files = files;
                        c.live_bytes = bytes;
                        c.live_skipped = skipped;
                    }
                }
                CleanupMsg::CleanDone {
                    id,
                    files,
                    bytes,
                    skipped,
                    error,
                } => {
                    if let Some(c) = self.cu.cats.iter_mut().find(|c| c.def.id == id) {
                        c.status = CatStatus::Ready;
                        c.files = files;
                        c.bytes = bytes;
                        c.skipped = skipped;
                        c.sel = false;
                    }
                    self.cu.session_files += files;
                    self.cu.session_bytes += bytes;
                    self.cu.session_skipped += skipped;
                    if let Some(e) = error {
                        self.cu
                            .session_errors
                            .push(format!("{}: {e}", cleanup::name_of(id)));
                    }
                }
                CleanupMsg::AllDone => {
                    if self.cu.cleaning {
                        self.cu.cleaning = false;
                        self.cu.scanning = false;
                        let bytes = self.cu.session_bytes;
                        let files = self.cu.session_files;
                        let skipped = self.cu.session_skipped;
                        let errs = self.cu.session_errors.clone();
                        if bytes > 0 {
                            let mut msg = format!(
                                "{} {} ({} {})",
                                tr(Tr::CleanupComplete),
                                format_bytes(bytes),
                                files,
                                tr(Tr::FilesDeleted)
                            );
                            if skipped > 0 {
                                msg.push_str(&format!(" · {skipped} {}", tr(Tr::CategorySkipped)));
                            }
                            self.toast(msg, ToastKind::Success);
                        } else if !errs.is_empty() {
                            self.toast(
                                format!("{} {}", tr(Tr::CleanupErrors), errs[0]),
                                ToastKind::Error,
                            );
                        } else if skipped > 0 {
                            self.toast(
                                format!(
                                    "{}. {} {}",
                                    tr(Tr::CleanupNothing),
                                    skipped,
                                    tr(Tr::CleanupNote)
                                ),
                                ToastKind::Warn,
                            );
                        } else {
                            self.toast(tr(Tr::CleanupNothing), ToastKind::Info);
                        }
                    } else {
                        self.cu.scanning = false;
                    }
                }
            }
        }
        let _ = ctx;
    }

    // -----------------------------------------------------------------------
    // Red
    // -----------------------------------------------------------------------

    pub fn ensure_adapters(&mut self, ctx: &Context) {
        if !self.adapters_loaded && self.net_rx.is_none() && self.net_busy.is_none() {
            self.spawn_load_adapters(ctx);
        }
    }

    pub fn spawn_load_adapters(&mut self, ctx: &Context) {
        if self.net_rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.net_rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = netops::list_adapters();
            let _ = tx.send(NetOp::Load(res));
            ctx.request_repaint();
        });
    }

    pub fn adapters_busy(&self) -> bool {
        self.net_rx.is_some() || self.net_busy.is_some()
    }

    pub fn apply_dns_to(
        &mut self,
        if_index: u32,
        servers: Option<Vec<String>>,
        adapter_name: String,
        ctx: &Context,
    ) {
        if !self.is_admin {
            self.toast(tr(Tr::AdminBannerNetwork), ToastKind::Warn);
            return;
        }
        if self.net_rx.is_some() || self.net_busy.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.net_rx = Some(rx);
        let label = match &servers {
            Some(list) if !list.is_empty() => format!("{} {}", tr(Tr::DnsApplying), adapter_name),
            _ => format!("{} {}", tr(Tr::DnsFlushSuccess), adapter_name),
        };
        self.net_busy = Some(label);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let refs: Option<Vec<&str>> = servers
                .as_ref()
                .map(|v| v.iter().map(|s| s.as_str()).collect());
            let result = netops::apply_dns(if_index, refs.as_deref());
            let adapters = if result.is_ok() {
                Some(netops::list_adapters().unwrap_or_default())
            } else {
                None
            };
            let _ = tx.send(NetOp::Dns { result, adapters });
            ctx.request_repaint();
        });
    }

    pub fn flush_dns(&mut self) {
        match netops::flush_dns() {
            Ok(_) => self.toast(tr(Tr::DnsFlushSuccess), ToastKind::Success),
            Err(e) => self.toast(e, ToastKind::Error),
        }
    }

    pub fn start_bench(&mut self, ctx: &Context) {
        if self.bench_rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.bench_rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = netops::bench_dns();
            let _ = tx.send(res);
            ctx.request_repaint();
        });
    }

    pub fn start_ping_bench(&mut self, ctx: &Context) {
        if self.ping_bench_rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.ping_bench_rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let res = netops::bench_ping();
            let _ = tx.send(res);
            ctx.request_repaint();
        });
    }

    fn handle_net_msgs(&mut self) {
        if let Some(rx) = &self.net_rx {
            match rx.try_recv() {
                Ok(op) => {
                    self.net_rx = None;
                    match op {
                        NetOp::Load(res) => {
                            self.net_busy = None;
                            match res {
                                Ok(list) => {
                                    self.adapters = list;
                                    self.adapters_loaded = true;
                                }
                                Err(e) => {
                                    self.adapters_loaded = true;
                                    self.toast(
                                        format!("{} {}", tr(Tr::Error), e),
                                        ToastKind::Error,
                                    );
                                }
                            }
                        }
                        NetOp::Dns { result, adapters } => {
                            self.net_busy = None;
                            match result {
                                Ok(_) => {
                                    if let Some(list) = adapters {
                                        self.adapters = list;
                                        self.adapters_loaded = true;
                                    }
                                    self.toast(tr(Tr::DnsFlushSuccess), ToastKind::Success);
                                }
                                Err(e) => self.toast(e, ToastKind::Error),
                            }
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.net_rx = None;
                    self.net_busy = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(rx) = &self.bench_rx {
            match rx.try_recv() {
                Ok(results) => {
                    self.bench_rx = None;
                    self.bench = Some(results);
                    self.toast(tr(Tr::DnsBenchRunning), ToastKind::Info);
                }
                Err(mpsc::TryRecvError::Disconnected) => self.bench_rx = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(rx) = &self.ping_bench_rx {
            match rx.try_recv() {
                Ok(results) => {
                    self.ping_bench_rx = None;
                    self.ping_bench = Some(results);
                    self.toast(tr(Tr::PingRunning), ToastKind::Info);
                }
                Err(mpsc::TryRecvError::Disconnected) => self.ping_bench_rx = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // Resumen: liberar RAM
    // -----------------------------------------------------------------------

    pub fn free_ram(&mut self, ctx: &Context) {
        if self.ram_rx.is_some() {
            return;
        }
        let procs: Vec<(u32, String)> = self
            .monitor
            .processes
            .iter()
            .map(|p: &ProcInfo| (p.pid, p.name.clone()))
            .collect();
        let self_pid = std::process::id();
        let (tx, rx) = mpsc::channel();
        self.ram_rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut sys = System::new().expect("initialize sysinfo");
            sys.refresh_memory();
            let before = sys.available_memory();
            let trimmed = win::trim_working_sets(&procs, self_pid);
            std::thread::sleep(Duration::from_millis(200));
            sys.refresh_memory();
            let after = sys.available_memory();
            let freed = after.saturating_sub(before);
            let _ = tx.send((trimmed, freed));
            ctx.request_repaint();
        });
    }

    pub fn empty_recycle_bin(&mut self) {
        match win::recycle_bin_info() {
            Ok((bytes, items)) if items > 0 => match win::empty_recycle_bin() {
                Ok(_) => self.toast(
                    format!(
                        "{} {} ({} {})",
                        tr(Tr::ActionEmptyBin),
                        format_bytes(bytes),
                        items,
                        tr(Tr::FilesDeleted)
                    ),
                    ToastKind::Success,
                ),
                Err(e) => self.toast(e, ToastKind::Error),
            },
            Ok(_) => self.toast(tr(Tr::CleanupNothing), ToastKind::Info),
            Err(e) => self.toast(e, ToastKind::Error),
        }
    }

    fn handle_other_msgs(&mut self) {
        if let Some(rx) = &self.ram_rx {
            match rx.try_recv() {
                Ok((trimmed, freed)) => {
                    self.ram_rx = None;
                    self.monitor.refresh_memory_only();
                    if trimmed == 0 {
                        self.toast(tr(Tr::AdminNeeded), ToastKind::Warn);
                    } else if freed > 5 * 1024 * 1024 {
                        self.toast(
                            format!(
                                "{} {} · {} {}.",
                                tr(Tr::ActionFreeRam),
                                format_bytes(freed),
                                trimmed,
                                tr(Tr::FilesDeleted)
                            ),
                            ToastKind::Success,
                        );
                    } else {
                        self.toast(
                            format!(
                                "{} {} {}",
                                tr(Tr::ActionFreeRam),
                                trimmed,
                                tr(Tr::FilesDeleted)
                            ),
                            ToastKind::Info,
                        );
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => self.ram_rx = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // Ajustes
    // -----------------------------------------------------------------------

    pub fn set_accent(&mut self, ctx: &Context, idx: usize) {
        let idx = idx % ACCENTS.len();
        self.accent_idx = idx;
        self.settings.accent = idx;
        self.p = if self.settings.appearance_style == 1 {
            Palette::new_amoled(idx)
        } else {
            Palette::new(idx)
        };
        theme::apply_style(ctx, &self.p);
        let _ = self.settings.save();
        self.toast(
            format!("Accent color: {}", ACCENTS[idx].name()),
            ToastKind::Info,
        );
    }

    pub fn set_refresh_secs(&mut self, secs: u64) {
        self.settings.refresh_secs = secs.clamp(1, 10);
        let _ = self.settings.save();
    }

    pub fn set_appearance_style(&mut self, ctx: &Context, style: usize) {
        self.settings.appearance_style = style;
        let accent_idx = self.accent_idx % ACCENTS.len();
        self.p = if style == 1 {
            Palette::new_amoled(accent_idx)
        } else {
            Palette::new(accent_idx)
        };
        theme::apply_style(ctx, &self.p);
        let _ = self.settings.save();
        let name = if style == 1 { "AMOLED" } else { "Dark" };
        self.toast(format!("Appearance style: {}", name), ToastKind::Info);
    }

    pub fn relaunch_admin(&mut self, ctx: &Context) {
        if win::relaunch_as_admin() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else {
            self.toast(
                "Could not request elevation (UAC canceled).",
                ToastKind::Warn,
            );
        }
    }

    pub fn open_data_folder(&mut self) {
        win::open_folder(&crate::format::data_dir());
    }

    // -----------------------------------------------------------------------
    // Barra lateral
    // -----------------------------------------------------------------------

    // -----------------------------------------------------------------------
    // Custom title bar (Linear style)
    // -----------------------------------------------------------------------

    /// Top bar without native decoration: macOS-style controls, back/forward,
    /// historial y zona de arrastre. Ocupa todo el ancho; el separador vertical
    /// continues the right border of the sidebar.
    fn title_bar_ui(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.p;
        let bar = ui.max_rect();
        let cy = bar.center().y;
        let sep_x = bar.left() + SIDEBAR_WIDTH - 0.5;

        let painter = ui.painter().clone();
        painter.hline(
            bar.x_range(),
            bar.bottom() - 0.5,
            Stroke::new(1.0, p.border),
        );
        painter.vline(sep_x, bar.y_range(), Stroke::new(1.0, p.border));

        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));

        // Drag zone: entire bar. Controls registered after have priority in egui hit-test.
        // tienen prioridad en el hit-test de egui.
        let drag = ui.interact(bar, Id::new("pulse_titlebar_drag"), Sense::click_and_drag());
        if drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }

        // ---- Controles de ventana (rojo / amarillo / verde) ----
        let light_colors = if focused {
            [
                Color32::from_rgb(0xF0, 0x69, 0x5E),
                Color32::from_rgb(0xF5, 0xBF, 0x4F),
                Color32::from_rgb(0x4C, 0xC6, 0x5D),
            ]
        } else {
            [Color32::from_rgb(0x45, 0x48, 0x4D); 3]
        };
        let mut win_cmd: Option<ViewportCommand> = None;
        for (i, base) in light_colors.into_iter().enumerate() {
            let center = egui::pos2(bar.left() + 20.0 + i as f32 * 20.0, cy);
            let hit = egui::Rect::from_center_size(center, vec2(18.0, 26.0));
            let resp = ui
                .interact(hit, Id::new(("pulse_light", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let lp = ui.painter_at(hit);
            let hovered = resp.hovered();
            let fill = if hovered {
                mix(base, Color32::WHITE, 0.16)
            } else {
                base
            };
            lp.circle_filled(center, 5.5, fill);
            if hovered {
                // Glifo sutil al pasar el cursor (×, −, +), como en macOS.
                let glyph = mix(fill, Color32::from_rgb(0x12, 0x13, 0x15), 0.62);
                let s = Stroke::new(1.3, glyph);
                match i {
                    0 => {
                        lp.line_segment([center + vec2(-2.3, -2.3), center + vec2(2.3, 2.3)], s);
                        lp.line_segment([center + vec2(2.3, -2.3), center + vec2(-2.3, 2.3)], s);
                    }
                    1 => {
                        lp.line_segment([center + vec2(-2.8, 0.0), center + vec2(2.8, 0.0)], s);
                    }
                    _ => {
                        lp.line_segment([center + vec2(-2.8, 0.0), center + vec2(2.8, 0.0)], s);
                        lp.line_segment([center + vec2(0.0, -2.8), center + vec2(0.0, 2.8)], s);
                    }
                }
            }
            if resp.clicked() {
                win_cmd = Some(match i {
                    0 => ViewportCommand::Close,
                    1 => ViewportCommand::Minimized(true),
                    _ => ViewportCommand::Maximized(!maximized),
                });
            }
        }
        if let Some(cmd) = win_cmd {
            self.history_open = false;
            ctx.send_viewport_cmd(cmd);
        }

        // ---- Back / forward / history ----
        let btn_w = 28.0;
        let gap = 2.0;
        let group_right = bar.left() + SIDEBAR_WIDTH - 14.0;
        let clock_cx = group_right - btn_w / 2.0;
        let fwd_cx = clock_cx - btn_w - gap;
        let back_cx = fwd_cx - btn_w - gap;
        let can_back = self.history_idx > 0;
        let can_fwd = self.history_idx + 1 < self.history.len();
        let btns = [
            (Icon::ArrowLeft, can_back, false),
            (Icon::ArrowRight, can_fwd, false),
            (Icon::Clock, true, self.history_open),
        ];
        let mut clicked = [false; 3];
        let mut clock_resp: Option<egui::Response> = None;
        for (k, (icon, enabled, active)) in btns.iter().enumerate() {
            let cx = back_cx + k as f32 * (btn_w + gap);
            let rect = egui::Rect::from_center_size(egui::pos2(cx, cy), vec2(btn_w, btn_w));
            let resp = ui.interact(
                rect,
                Id::new(("pulse_navbtn", k)),
                if *enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            let resp = if *enabled {
                resp.on_hover_cursor(egui::CursorIcon::PointingHand)
            } else {
                resp
            };
            let hovered = *enabled && resp.hovered();
            let t = ctx.animate_bool_responsive(resp.id.with("hint"), hovered);
            if ui.is_rect_visible(rect) {
                let bp = ui.painter_at(rect);
                let cr = CornerRadius::same(6);
                if *active {
                    bp.rect_filled(rect, cr, with_alpha(p.accent, 26));
                } else if t > 0.01 {
                    bp.rect_filled(rect, cr, with_alpha(p.text, (t * 16.0) as u8));
                }
                let color = if *active {
                    p.accent
                } else if !*enabled {
                    with_alpha(p.muted, 140)
                } else {
                    mix(p.text_2, p.text, t)
                };
                paint_icon(&bp, rect.shrink(4.0), *icon, color, 0.9);
            }
            clicked[k] = resp.clicked();
            if k == 2 {
                clock_resp = Some(resp);
            }
        }

        if clicked[0] {
            self.nav_back(ctx);
        }
        if clicked[1] {
            self.nav_forward(ctx);
        }

        // ---- Floating history menu ----
        let mut open = self.history_open && !clicked[0] && !clicked[1];
        if clicked[2] {
            open = !open;
        }
        let hist_len = self.history.len();
        let hist_idx = self.history_idx;
        let entries: Vec<Page> = self.history.iter().rev().copied().collect();
        let mut jump: Option<usize> = None;
        if let Some(clock_resp) = &clock_resp {
            let popup_frame = Frame::new()
                .fill(p.card_2)
                .stroke(Stroke::new(1.0, p.border_strong))
                .corner_radius(8)
                .inner_margin(Margin::same(6))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha(110),
                });
            egui::Popup::from_response(clock_resp)
                .open_bool(&mut open)
                .align(egui::RectAlign::BOTTOM_END)
                .gap(6.0)
                .width(SIDEBAR_WIDTH - 32.0)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
                .frame(popup_frame)
                .show(|ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 1.0);
                    for (rev_pos, page) in entries.iter().enumerate() {
                        let idx = hist_len - 1 - rev_pos;
                        let (label, icon) = page_nav(*page);
                        if Self::history_row(ui, &p, icon, label, idx == hist_idx) {
                            jump = Some(idx);
                        }
                    }
                });
        }
        self.history_open = open;
        if let Some(idx) = jump {
            self.jump_history(idx, ctx);
        }
    }

    /// History row: icon, page name, and current page marker.
    fn history_row(ui: &mut Ui, p: &Palette, icon: Icon, label: &str, current: bool) -> bool {
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if ui.is_rect_visible(rect) {
            let hovered = resp.hovered();
            let t = ui
                .ctx()
                .animate_bool_responsive(resp.id.with("hrow"), hovered && !current);
            let painter = ui.painter_at(rect);
            let cr = CornerRadius::same(6);
            if current {
                painter.rect_filled(rect, cr, with_alpha(p.accent, 24));
            } else if t > 0.01 {
                painter.rect_filled(rect, cr, with_alpha(p.text, (t * 14.0) as u8));
            }
            let icol = if current {
                p.accent
            } else {
                mix(p.text_2, p.text, t)
            };
            let irect = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 17.0, rect.center().y),
                vec2(14.0, 14.0),
            );
            paint_icon(&painter, irect, icon, icol, 1.05);
            painter.text(
                egui::pos2(rect.left() + 33.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                if current {
                    font_semi(12.5)
                } else {
                    font_reg(12.5)
                },
                if current {
                    p.text
                } else {
                    mix(p.text_2, p.text, t)
                },
            );
            if current {
                painter.circle_filled(
                    egui::pos2(rect.right() - 13.0, rect.center().y),
                    3.0,
                    p.accent,
                );
            }
        }
        resp.clicked()
    }

    fn sidebar_ui(&mut self, ui: &mut Ui, ctx: &Context) {
        let p = self.p;
        // Marca compacta
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 9.0;
            let (rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(7), p.accent);
            paint_icon(&painter, rect.shrink(6.5), Icon::Pulse, p.on_accent, 1.5);
            ui.label(RichText::new("Pulse").font(font_semi(15.0)).color(p.text));
            ui.label(
                RichText::new("Optimizer")
                    .font(font_reg(12.0))
                    .color(p.muted),
            );
        });
        ui.add_space(20.0);
        let menu_label = if self.settings.language == Language::Es {
            "MENÚ"
        } else {
            "MENU"
        };
        ui.label(
            RichText::new(menu_label)
                .font(font_semi(10.0))
                .color(p.muted),
        );
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing = vec2(0.0, 2.0);

        let mut go: Option<Page> = None;
        let width = ui.available_width();
        for (page, label_key, ic) in NAV {
            let selected = self.page == page;
            let (rect, resp) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if ui.is_rect_visible(rect) {
                let hovered = resp.hovered();
                let hover_t = ui
                    .ctx()
                    .animate_bool_responsive(resp.id.with("nav"), hovered);
                let painter = ui.painter_at(rect);
                let cr = CornerRadius::same(6);
                if selected {
                    painter.rect_filled(rect, cr, p.accent_soft);
                    let bar = egui::Rect::from_min_size(
                        egui::pos2(rect.left() + 1.0, rect.center().y - 8.0),
                        vec2(2.0, 16.0),
                    );
                    painter.rect_filled(bar, CornerRadius::same(1), p.accent);
                } else if hover_t > 0.01 {
                    painter.rect_filled(rect, cr, with_alpha(p.card, (hover_t * 255.0) as u8));
                }
                let irect = egui::Rect::from_center_size(
                    egui::pos2(rect.left() + 19.0, rect.center().y),
                    vec2(16.0, 16.0),
                );
                paint_icon(
                    &painter,
                    irect,
                    ic,
                    if selected {
                        p.accent
                    } else {
                        mix(p.text_2, p.text, hover_t)
                    },
                    1.0,
                );
                let text_color = if selected {
                    p.text
                } else {
                    mix(p.text_2, p.text, hover_t)
                };
                painter.text(
                    egui::pos2(rect.left() + 35.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    tr(label_key),
                    if selected {
                        font_semi(13.0)
                    } else {
                        font_reg(13.0)
                    },
                    text_color,
                );
                if page == Page::Optimize {
                    let active = self
                        .tweak_status
                        .iter()
                        .filter(|(_, s)| *s != TweakStatus::Inactive)
                        .count();
                    if active > 0 {
                        let b = egui::Rect::from_min_size(
                            egui::pos2(rect.right() - 30.0, rect.center().y - 8.0),
                            vec2(22.0, 16.0),
                        );
                        painter.rect_filled(b, CornerRadius::same(4), with_alpha(p.accent, 24));
                        painter.text(
                            b.center(),
                            Align2::CENTER_CENTER,
                            active.to_string(),
                            font_semi(10.0),
                            p.accent,
                        );
                    }
                }
            }
            if resp.clicked() {
                go = Some(page);
            }
        }
        if let Some(page) = go {
            self.navigate(page, ctx);
        }

        // Bloque inferior anclado al fondo
        let bottom_h = if self.is_admin { 82.0 } else { 142.0 };
        let avail = ui.available_height();
        if avail > bottom_h + 8.0 {
            ui.add_space(avail - bottom_h - 4.0);
        } else {
            ui.add_space(12.0);
        }
        Frame::new()
            .fill(p.card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(8)
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (irect, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                    let painter = ui.painter_at(irect);
                    let c = if self.is_admin { p.green } else { p.amber };
                    painter.rect_filled(irect, CornerRadius::same(6), with_alpha(c, 22));
                    paint_icon(&painter, irect.shrink(5.5), Icon::Shield, c, 1.1);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            RichText::new(if self.is_admin {
                                tr(Tr::StateEnabled)
                            } else {
                                tr(Tr::StateDisabled)
                            })
                            .font(font_semi(12.0))
                            .color(p.text),
                        );
                        ui.label(
                            RichText::new(if self.is_admin {
                                "ADMIN"
                            } else {
                                tr(Tr::AdminNeeded)
                            })
                            .font(font_reg(10.5))
                            .color(if self.is_admin {
                                p.text_2
                            } else {
                                p.amber
                            }),
                        );
                    });
                });
                if !self.is_admin {
                    let full_w = ui.available_width();
                    let (brect, bresp) = ui.allocate_exact_size(vec2(full_w, 28.0), Sense::click());
                    let bresp = bresp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(tr(Tr::AdminTip));
                    if ui.is_rect_visible(brect) {
                        let hovered = bresp.hovered();
                        let painter = ui.painter_at(brect);
                        let cr = CornerRadius::same(6);
                        painter.rect_filled(
                            brect,
                            cr,
                            if hovered { p.card_hover } else { p.card_2 },
                        );
                        painter.rect_stroke(
                            brect,
                            cr,
                            Stroke::new(1.0, if hovered { p.border_strong } else { p.border }),
                            StrokeKind::Inside,
                        );
                        let label = tr(Tr::RelaunchAdminBtn);
                        let font = font_semi(11.0);
                        let g = painter.layout_no_wrap(label.to_string(), font.clone(), p.text);
                        let icon_size = 12.0;
                        let gap = 5.0;
                        let content = icon_size + gap + g.size().x;
                        let sx = brect.center().x - content / 2.0;
                        let irect = egui::Rect::from_center_size(
                            egui::pos2(sx + icon_size / 2.0, brect.center().y),
                            vec2(icon_size, icon_size),
                        );
                        paint_icon(&painter, irect, Icon::Shield, p.text_2, 1.0);
                        painter.text(
                            egui::pos2(sx + icon_size + gap, brect.center().y),
                            Align2::LEFT_CENTER,
                            label,
                            font,
                            p.text,
                        );
                    }
                    if bresp.clicked() {
                        self.relaunch_admin(ctx);
                    }
                }
            });
        ui.add_space(8.0);
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .font(font_reg(10.0))
                    .color(p.muted),
            );
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(pg) = self.pending_page.take() {
            self.navigate(pg, &ctx);
        }

        // Canales y refresco del monitor
        self.handle_cleanup_msgs(&ctx);
        self.handle_net_msgs();
        self.handle_other_msgs();
        let interval = Duration::from_secs(self.settings.refresh_secs.max(1));
        self.monitor.tick(interval);
        // Request repaint at 1 second intervals (reduces CPU wakeups vs 150ms).
        // Active monitoring and animations will request more frequent repaints as needed.
        ctx.request_repaint_after(Duration::from_secs(1));

        // Active page: periodic refreshes
        if self.page == Page::Optimize {
            let due = self
                .last_tweak_refresh
                .map(|t| t.elapsed() >= Duration::from_secs(2))
                .unwrap_or(true);
            if due {
                self.refresh_optimize();
            }
        }

        // Game process detection: auto-boost on enter, auto-restore on exit.
        // Review every second regardless of active page.
        if self.gaming_last_poll.elapsed() >= Duration::from_secs(1) {
            self.gaming_last_poll = Instant::now();
            let procs = &self.monitor.processes;
            let self_pid = std::process::id();
            let is_admin = self.is_admin;

            if self.gaming.active {
                // If boost active, check if the game is no longer running.
                let still_running = self
                    .gaming
                    .game_pid
                    .map(|pid| procs.iter().any(|p| p.pid == pid && p.pid != self_pid))
                    .unwrap_or(false);
                if !still_running {
                    if let Some(ls) = self.gaming.end_boost() {
                        self.toast(
                            format!(
                                "{} {} ({}s)",
                                tr(Tr::GamingSessionEnded),
                                ls.game,
                                ls.duration_secs
                            ),
                            ToastKind::Info,
                        );
                    }
                }
            } else if self.gaming.cfg.auto_boost {
                // If no boost and auto-boost is enabled, search for a game.
                if let Some((profile, pid)) = detect_game_process(&self.gaming.cfg.games, &procs) {
                    if self
                        .gaming
                        .cfg
                        .games
                        .iter()
                        .any(|g| g.id == profile.id && g.enabled)
                    {
                        let result = self.gaming.begin_boost(
                            Some(profile),
                            Some(pid),
                            is_admin,
                            &procs,
                            self_pid,
                        );
                        match result {
                            Ok(notes) => {
                                if notes.iter().any(|n| n.ok) {
                                    self.toast(
                                        format!(
                                            "{} {}",
                                            tr(Tr::GamingBoostActive),
                                            self.gaming.game_name.as_deref().unwrap_or("")
                                        ),
                                        ToastKind::Success,
                                    );
                                }
                            }
                            Err(e) => self.toast(e, ToastKind::Error),
                        }
                    }
                }
            }
        }

        let p = self.p;

        // Custom title bar (replaces native Windows title bar).
        egui::Panel::top("pulse_titlebar")
            .exact_size(TITLE_BAR_HEIGHT)
            .resizable(false)
            .frame(Frame::new().fill(p.card))
            .show(ui, |ui| {
                self.title_bar_ui(ui, &ctx);
            });

        let sidebar = egui::Panel::left("pulse_sidebar")
            .exact_size(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(Frame::new().fill(p.sidebar).inner_margin(Margin {
                left: 14,
                right: 14,
                top: 16,
                bottom: 12,
            }))
            .show(ui, |ui| {
                self.sidebar_ui(ui, &ctx);
            });
        ui.painter().vline(
            sidebar.response.rect.right() - 0.5,
            sidebar.response.rect.y_range(),
            Stroke::new(1.0, p.border),
        );

        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.bg))
            .show(ui, |ui| {
                Frame::new()
                    .inner_margin(Margin {
                        left: 24,
                        right: 24,
                        top: 18,
                        bottom: 14,
                    })
                    .show(ui, |ui| match self.page {
                        Page::Dashboard => self.page_dashboard(ui),
                        Page::Cleanup => {
                            if !self.cu.scan_started {
                                self.start_scan(&ctx);
                            }
                            self.page_cleanup(ui);
                        }
                        Page::Optimize => self.page_optimize(ui),
                        Page::Startup => {
                            if !self.startup_loaded {
                                self.ensure_startup();
                            }
                            self.page_startup(ui);
                        }
                        Page::Processes => self.page_processes(ui),
                        Page::Network => self.page_network(ui),
                        Page::Gaming => p_gaming::page_gaming(self, ui),
                        Page::Services => p_services::page_services(self, ui),
                        Page::Settings => self.page_settings(ui),
                    });
            });

        self.draw_confirm(&ctx);
        self.draw_toast(&ctx);
    }
}

// ---------------------------------------------------------------------------
// Utilities shared by pages
// ---------------------------------------------------------------------------

impl App {
    /// Page header with buttons on the right.
    pub(crate) fn header(
        &self,
        ui: &mut Ui,
        title: &str,
        subtitle: &str,
        right: impl FnOnce(&mut Ui),
    ) {
        widgets::page_header(ui, &self.p, title, subtitle, right);
        ui.add_space(14.0);
    }

    pub(crate) fn admin_banner(&self, ui: &mut Ui, text: &str) {
        let p = self.p;
        Frame::new()
            .fill(with_alpha(p.amber, 12))
            .stroke(Stroke::new(1.0, with_alpha(p.amber, 46)))
            .corner_radius(8)
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (irect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    paint_icon(ui.painter(), irect, Icon::Shield, p.amber, 1.1);
                    ui.add(
                        egui::Label::new(RichText::new(text).font(font_reg(12.5)).color(p.text))
                            .wrap(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(if self.is_admin { "ADMIN" } else { "" })
                                .font(font_semi(10.0))
                                .color(p.muted),
                        );
                    });
                });
            });
    }
}

/// Formatea una fecha de copia de seguridad para la UI de ajustes.
pub fn backup_date(ts: u64) -> String {
    format_unix_date(ts)
}

/// Menu text for a page.
/// Label and navigation icon of a page (for history).
pub fn page_nav(page: Page) -> (&'static str, Icon) {
    NAV.iter()
        .find(|(pg, _, _)| *pg == page)
        .map(|(_, key, ic)| (tr(*key), *ic))
        .unwrap_or((tr(Tr::NavDashboard), Icon::Grid))
}

pub fn page_title(page: Page) -> &'static str {
    NAV.iter()
        .find(|(p, _, _)| *p == page)
        .map(|(_, l, _)| tr(*l))
        .unwrap_or("")
}

#[allow(dead_code)]
fn _unused(p: &Palette, ui: &Ui) {
    let _ = (p, ui, font_bold(12.0), ScrollArea::vertical(), font_bold);
}

#[allow(dead_code)]
pub fn _keep_icon() -> Icon {
    Icon::Search
}
