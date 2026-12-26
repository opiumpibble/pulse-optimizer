//! Localization system for Pulse Optimizer.
//! English is the primary language; Spanish is available as a secondary option.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    En,
    Es,
}

impl Language {
    pub fn all() -> [Language; 2] {
        [Language::En, Language::Es]
    }

    pub fn label(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Es => "Español",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Es => "es",
        }
    }
}

impl Default for Language {
    fn default() -> Self {
        Language::En
    }
}

/// Translation key used throughout the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tr {
    // App
    AppName,
    AppVersion,

    // Navigation
    NavDashboard,
    NavCleanup,
    NavOptimize,
    NavStartup,
    NavProcesses,
    NavNetwork,
    NavSettings,

    // Dashboard
    DashboardTitle,
    DashboardSubtitle,
    UptimeLabel,
    CpuTitle,
    CpuCores,
    CpuFreq,
    RamTitle,
    RamUsedOf,
    RamAvailable,
    GpuTitle,
    GpuUsage,
    GpuVram,
    GpuNotDetected,
    DiskTitle,
    DiskFreeOf,
    DiskFs,
    RealTimeActivity,
    RefreshRate,
    Equipment,
    EquipmentName,
    EquipmentOS,
    EquipmentKernel,
    EquipmentCpu,
    EquipmentRam,
    EquipmentGpu,
    EquipmentUptime,
    Drives,
    DriveCount,
    DriveLabel,
    DriveFree,
    DriveUsed,
    QuickActions,
    ActionFreeRam,
    ActionFreeRamDesc,
    ActionEmptyBin,
    ActionEmptyBinDesc,
    ActionFlushDns,
    ActionFlushDnsDesc,
    ActionScanJunk,
    ActionScanJunkDesc,
    AdminTip,

    // Cleanup
    CleanupTitle,
    CleanupSubtitle,
    Scanning,
    Cleaning,
    Rescan,
    FilesFound,
    RecoverableSpace,
    Selected,
    ScanningCategory,
    NoFilesFound,
    Categories,
    SelectAll,
    DeselectAll,
    CleanSelection,
    CleaningProgress,
    FilesDeleted,
    CleanupComplete,
    CleanupSkipped,
    CleanupErrors,
    CleanupNothing,
    CategoryIdle,
    CategoryScanning,
    CategoryCleaning,
    CategoryReady,
    CategorySize,
    CategoryFiles,
    CategorySkipped,
    AdminRequired,
    CleanupNote,

    // Cleanup categories
    CatUserTemp,
    CatUserTempDesc,
    CatWindowsTemp,
    CatWindowsTempDesc,
    CatWindowsUpdate,
    CatWindowsUpdateDesc,
    CatPrefetch,
    CatPrefetchDesc,
    CatRecycleBin,
    CatRecycleBinDesc,
    CatErrorReports,
    CatErrorReportsDesc,
    CatBrowserCache,
    CatBrowserCacheDesc,
    CatShaderCache,
    CatShaderCacheDesc,

    // Optimize
    OptimizeTitle,
    OptimizeSubtitle,
    RestoreAll,
    RestoreAllConfirm,
    RestoreAllConfirmAdmin,
    QuickProfiles,
    ProfilesDesc,
    ProfileGaming,
    ProfileGamingDesc,
    ProfilePrivacy,
    ProfilePrivacyDesc,
    ProfileLight,
    ProfileLightDesc,
    Applied,
    ApplyProfile,
    ProfileApplied,
    PowerPlanTitle,
    PowerPlanDesc,
    PowerPlanActive,
    PowerPlanSaver,
    PowerPlanBalanced,
    PowerPlanHigh,
    PowerPlanUltimate,
    PowerPlanNote,
    PowerPlanCreateFailed,
    PowerPlanDuplicateFailed,
    SystemTweaks,
    SystemTweaksAdmin,
    FilterAll,
    FilterGaming,
    FilterPrivacy,
    FilterInterface,
    FilterNetwork,
    StatusActive,
    StatusPartial,
    StatusInactive,
    RiskLow,
    RiskMedium,
    AdminNeeded,
    BackupCount,
    TweakGameDvr,
    TweakGameDvrDesc,
    TweakGameDvrNote,
    TweakGameMode,
    TweakGameModeDesc,
    TweakGameModeNote,
    TweakMouseAccel,
    TweakMouseAccelDesc,
    TweakMouseAccelNote,
    TweakGpuScheduling,
    TweakGpuSchedulingDesc,
    TweakGpuSchedulingNote,
    TweakPrioritySep,
    TweakPrioritySepDesc,
    TweakPrioritySepNote,
    TweakTelemetry,
    TweakTelemetryDesc,
    TweakTelemetryNote,
    TweakAdId,
    TweakAdIdDesc,
    TweakAdIdNote,
    TweakStartSuggestions,
    TweakStartSuggestionsDesc,
    TweakStartSuggestionsNote,
    TweakBingSearch,
    TweakBingSearchDesc,
    TweakBingSearchNote,
    TweakRestartApps,
    TweakRestartAppsDesc,
    TweakRestartAppsNote,
    TweakUiAnimations,
    TweakUiAnimationsDesc,
    TweakUiAnimationsNote,
    TweakTransparency,
    TweakTransparencyDesc,
    TweakTransparencyNote,
    TweakStartupDelay,
    TweakStartupDelayDesc,
    TweakStartupDelayNote,
    TweakTcpNodelay,
    TweakTcpNodelayDesc,
    TweakTcpNodelayNote,

    // Startup
    StartupTitle,
    StartupSubtitle,
    Reload,
    EnabledCount,
    DisabledCount,
    TotalCount,
    SearchPlaceholder,
    AdminBannerStartup,
    NoStartupItems,
    NoStartupItemsMsg,
    NoSearchResults,
    NoSearchResultsMsg,
    StateEnabled,
    StateDisabled,
    StateRequiresAdmin,
    ToggleTooltipAdmin,
    StartupNote,

    // Processes
    ProcessesTitle,
    ProcessesSubtitle,
    ProcessCount,
    SearchProcesses,
    SortBy,
    SortName,
    SortCpu,
    SortMem,
    ShowingOf,
    CpuTotal,
    MemTotal,
    NoProcessResults,
    Pid,
    Cpu,
    Memory,
    Action,
    ProcessCol,
    KillProcess,
    KillConfirmTitle,
    KillConfirmMsg,
    KillConfirmBtn,
    Protected,

    // Network
    NetworkTitle,
    NetworkSubtitle,
    FlushDns,
    RefreshAdapters,
    AdminBannerNetwork,
    AdaptersConnected,
    AdaptersLoading,
    NoAdapters,
    NoAdaptersDesc,
    AdapterConnected,
    Ipv4,
    DnsLabel,
    DnsAuto,
    DnsCustom,
    DnsPresetLabel,
    DnsAutoTooltip,
    DnsApply,
    DnsApplying,
    DnsFlushSuccess,
    DnsFlushError,
    DnsBenchTitle,
    DnsBenchDesc,
    DnsBenchBtn,
    DnsBenchRunning,
    DnsBenchResult,
    DnsBenchBest,
    DnsBenchNoResponse,
    DnsBenchNote,

    PingTitle,
    PingDesc,
    PingBtn,
    PingRunning,
    PingResult,
    PingBest,
    PingNoResponse,
    PingNote,

    // Juego / Modo Juego
    NavGaming,
    GamingTitle,
    GamingSubtitle,
    GamingMode,
    GamingModeDesc,
    GamingAutoBoost,
    GamingAutoBoostDesc,
    GamingBoostBtn,
    GamingStopBtn,
    GamingBoostActive,
    GamingSessionEnded,
    GamingStatus,
    GamingStatusActive,
    GamingStatusInactive,
    GamingAppliedActions,
    GamingPowerPlan,
    GamingPowerPlanDesc,
    GamingPriority,
    GamingPriorityDesc,
    GamingAffinity,
    GamingAffinityDesc,
    GamingPurgeStandby,
    GamingPurgeStandbyDesc,
    GamingMuteNotifications,
    GamingMuteNotificationsDesc,
    GamingPauseUpdates,
    GamingPauseUpdatesDesc,
    GamingSuspendBg,
    GamingSuspendBgDesc,
    GamingTimerResolution,
    GamingTimerResolutionDesc,
    GamingMyGames,
    GamingMyGamesSubtitle,
    GamingAddGame,
    GamingAddGameDesc,
    GamingManualExe,
    GamingManualExeDesc,
    GamingSource,
    GamingSourceSteam,
    GamingSourceEpic,
    GamingSourceManual,
    GamingEnabled,
    GamingLaunch,
    GamingEditProfile,
    GamingRemove,
    GamingRemoveConfirm,
    GamingRescan,
    GamingRescanDesc,
    GamingIgnored,
    GamingRestoreRemoved,
    GamingNoGames,
    GamingNoGamesDesc,
    GamingLastSession,
    GamingLastSessionDesc,
    GamingDuration,
    GamingActionsApplied,
    GamingAdminRequired,
    GamingAdminRequiredDesc,
    GamingBgApps,
    GamingBgAppsDesc,
    GamingBgAppDefaultOn,
    GamingBgAppDefaultOff,
    GamingRecovered,

    // Servicios
    NavServices,
    ServicesTitle,
    ServicesSubtitle,
    ServicesAdminRequired,
    ServicesFilter,
    ServicesApplyGamer,
    ServicesGamerPresetApplied,
    ServicesAlready,
    ServicesFailed,
    ServicesRevertAll,
    ServicesReverted,
    ServicesSkipped,
    ServicesRevertDesc,
    ServicesNoResults,

    // Settings
    SettingsTitle,
    SettingsSubtitle,
    AppearanceTitle,
    AppearanceDesc,
    AppearanceStyleTitle,
    AppearanceStyleDesc,
    AppearanceDark,
    AppearanceAmoled,
    MonitorSection,
    MonitorDesc,
    RefreshEvery,
    DataBackups,
    DataFolder,
    OpenDataFolder,
    BackupsCount,
    BackupsDesc,
    RestoreBackups,
    RestoreBackupsConfirm,
    AdminSection,
    AdminDesc,
    RelaunchAdmin,
    AboutTitle,
    AboutDesc,
    VersionLabel,
    EditionLabel,
    LibsLabel,
    LangLabel,
    LangDesc,

    // Common
    Ok,
    Cancel,
    Close,
    Yes,
    No,
    Save,
    Apply,
    Reset,
    Loading,
    Error,
    Success,
    Warning,
    Info,
    None,
    Unknown,
    Bytes,
    KB,
    MB,
    GB,
    TB,
    Percent,
    Ms,
    Sec,
    Min,
    Hours,
    Days,
    More,

    // Format / Utility
    LessThanMin,
    UptimeDay,
    UptimeHour,
    UptimeMin,
    UptimeSec,

    // NetOps / Network
    AdminRequiredDns,
    DnsFlushFailed,
    DnsApplyFailed,
    AdapterNotFound,

    // Settings page
    MonitorTitle,
    MonitorSubtitle,
    RefreshIntervalShort,
    RefreshIntervalLong,
    DataBackupsTitle,
    AdminSectionTitle,
    AdminSectionDesc,
    RelaunchAdminBtn,

    // Win / System
    RecycleBinQueryFailed,
    RecycleBinEmptyFailed,
    ProcessTrimFailed,
    AdminRelaunchFailed,
    DarkTitlebarFailed,
    HiddenExecFailed,

    // Theme
    ColorAmber,
    ColorCyan,
    ColorViolet,
    ColorEmerald,

    // Tweaks
    TweakRevertFailed,
    TweakRevertPartial,
}

struct Translator {
    en: HashMap<Tr, &'static str>,
    es: HashMap<Tr, &'static str>,
}

impl Translator {
    fn new() -> Self {
        let mut en = HashMap::new();
        let mut es = HashMap::new();

        // App
        en.insert(Tr::AppName, "Pulse Optimizer");
        es.insert(Tr::AppName, "Pulse Optimizer");
        en.insert(Tr::AppVersion, "Version 1.0.0");
        es.insert(Tr::AppVersion, "Versión 1.0.0");

        // Navigation
        en.insert(Tr::NavDashboard, "Dashboard");
        es.insert(Tr::NavDashboard, "Resumen");
        en.insert(Tr::NavCleanup, "Cleanup");
        es.insert(Tr::NavCleanup, "Limpieza");
        en.insert(Tr::NavOptimize, "Optimize");
        es.insert(Tr::NavOptimize, "Optimización");
        en.insert(Tr::NavStartup, "Startup");
        es.insert(Tr::NavStartup, "Inicio");
        en.insert(Tr::NavProcesses, "Processes");
        es.insert(Tr::NavProcesses, "Procesos");
        en.insert(Tr::NavNetwork, "Network & DNS");
        es.insert(Tr::NavNetwork, "Red y DNS");
        en.insert(Tr::NavSettings, "Settings");
        es.insert(Tr::NavSettings, "Ajustes");

        // Dashboard
        en.insert(Tr::DashboardTitle, "System Overview");
        es.insert(Tr::DashboardTitle, "Resumen del sistema");
        en.insert(
            Tr::DashboardSubtitle,
            "Real-time system stats and quick maintenance actions.",
        );
        es.insert(
            Tr::DashboardSubtitle,
            "Estado del sistema en tiempo real y acciones rápidas de mantenimiento.",
        );
        en.insert(Tr::UptimeLabel, "Active for");
        es.insert(Tr::UptimeLabel, "Activo desde hace");
        en.insert(Tr::CpuTitle, "PROCESSOR");
        es.insert(Tr::CpuTitle, "PROCESADOR");
        en.insert(Tr::CpuCores, "cores");
        es.insert(Tr::CpuCores, "núcleos");
        en.insert(Tr::CpuFreq, "GHz");
        es.insert(Tr::CpuFreq, "GHz");
        en.insert(Tr::RamTitle, "MEMORY (RAM)");
        es.insert(Tr::RamTitle, "MEMORIA RAM");
        en.insert(Tr::RamUsedOf, "of");
        es.insert(Tr::RamUsedOf, "de");
        en.insert(Tr::RamAvailable, "available");
        es.insert(Tr::RamAvailable, "disponibles");
        en.insert(Tr::GpuTitle, "GRAPHICS");
        es.insert(Tr::GpuTitle, "GRÁFICA");
        en.insert(Tr::GpuUsage, "Usage");
        es.insert(Tr::GpuUsage, "Uso");
        en.insert(Tr::GpuVram, "VRAM");
        es.insert(Tr::GpuVram, "VRAM");
        en.insert(Tr::GpuNotDetected, "Not detected");
        es.insert(Tr::GpuNotDetected, "No detectada");
        en.insert(Tr::DiskTitle, "MAIN DISK");
        es.insert(Tr::DiskTitle, "DISCO PRINCIPAL");
        en.insert(Tr::DiskFreeOf, "free of");
        es.insert(Tr::DiskFreeOf, "libres de");
        en.insert(Tr::DiskFs, "");
        es.insert(Tr::DiskFs, "");
        en.insert(Tr::RealTimeActivity, "Real-time Activity");
        es.insert(Tr::RealTimeActivity, "Actividad en tiempo real");
        en.insert(Tr::RefreshRate, "Every");
        es.insert(Tr::RefreshRate, "Cada");
        en.insert(Tr::Equipment, "System");
        es.insert(Tr::Equipment, "Equipo");
        en.insert(Tr::EquipmentName, "Name");
        es.insert(Tr::EquipmentName, "Nombre");
        en.insert(Tr::EquipmentOS, "OS");
        es.insert(Tr::EquipmentOS, "Sistema");
        en.insert(Tr::EquipmentKernel, "Kernel");
        es.insert(Tr::EquipmentKernel, "Kernel");
        en.insert(Tr::EquipmentCpu, "Processor");
        es.insert(Tr::EquipmentCpu, "Procesador");
        en.insert(Tr::EquipmentRam, "Memory");
        es.insert(Tr::EquipmentRam, "Memoria");
        en.insert(Tr::EquipmentGpu, "Graphics");
        es.insert(Tr::EquipmentGpu, "Gráfica");
        en.insert(Tr::EquipmentUptime, "Uptime");
        es.insert(Tr::EquipmentUptime, "Arranque");
        en.insert(Tr::Drives, "Drives");
        es.insert(Tr::Drives, "Unidades");
        en.insert(Tr::DriveCount, "drives");
        es.insert(Tr::DriveCount, "unidades");
        en.insert(Tr::DriveLabel, "");
        es.insert(Tr::DriveLabel, "");
        en.insert(Tr::DriveFree, "free of");
        es.insert(Tr::DriveFree, "libres de");
        en.insert(Tr::DriveUsed, "used");
        es.insert(Tr::DriveUsed, "usados");
        en.insert(Tr::QuickActions, "Quick Actions");
        es.insert(Tr::QuickActions, "Acciones rápidas");
        en.insert(Tr::ActionFreeRam, "Free RAM");
        es.insert(Tr::ActionFreeRam, "Liberar memoria RAM");
        en.insert(Tr::ActionFreeRamDesc, "Trim working sets of idle processes");
        es.insert(
            Tr::ActionFreeRamDesc,
            "Recorta la memoria en uso de procesos inactivos",
        );
        en.insert(Tr::ActionEmptyBin, "Empty Recycle Bin");
        es.insert(Tr::ActionEmptyBin, "Vaciar papelera de reciclaje");
        en.insert(Tr::ActionEmptyBinDesc, "Permanently delete removed files");
        es.insert(
            Tr::ActionEmptyBinDesc,
            "Elimina definitivamente los archivos borrados",
        );
        en.insert(Tr::ActionFlushDns, "Flush DNS Cache");
        es.insert(Tr::ActionFlushDns, "Vaciar caché DNS");
        en.insert(
            Tr::ActionFlushDnsDesc,
            "Force Windows to resolve domains from scratch",
        );
        es.insert(
            Tr::ActionFlushDnsDesc,
            "Fuerza a Windows a resolver los dominios desde cero",
        );
        en.insert(Tr::ActionScanJunk, "Scan Junk Files");
        es.insert(Tr::ActionScanJunk, "Analizar archivos basura");
        en.insert(
            Tr::ActionScanJunkDesc,
            "Find temporary files and caches to clean",
        );
        es.insert(
            Tr::ActionScanJunkDesc,
            "Busca temporales y cachés que se pueden borrar",
        );
        en.insert(
            Tr::AdminTip,
            "Tip: run Pulse as administrator to access all system functions.",
        );
        es.insert(Tr::AdminTip, "Consejo: ejecuta Pulse como administrador para acceder a todas las funciones del sistema.");

        // Cleanup
        en.insert(Tr::CleanupTitle, "File Cleanup");
        es.insert(Tr::CleanupTitle, "Limpieza de archivos");
        en.insert(
            Tr::CleanupSubtitle,
            "Analyze and safely delete unnecessary temporary files.",
        );
        es.insert(
            Tr::CleanupSubtitle,
            "Analiza y elimina archivos temporales innecesarios de forma segura.",
        );
        en.insert(Tr::Scanning, "Scanning…");
        es.insert(Tr::Scanning, "Analizando…");
        en.insert(Tr::Cleaning, "Cleaning…");
        es.insert(Tr::Cleaning, "Limpiando…");
        en.insert(Tr::Rescan, "Scan Again");
        es.insert(Tr::Rescan, "Analizar de nuevo");
        en.insert(Tr::FilesFound, "FILES FOUND");
        es.insert(Tr::FilesFound, "ARCHIVOS ENCONTRADOS");
        en.insert(Tr::RecoverableSpace, "RECOVERABLE SPACE");
        es.insert(Tr::RecoverableSpace, "ESPACIO RECUPERABLE");
        en.insert(Tr::Selected, "SELECTED");
        es.insert(Tr::Selected, "SELECCIONADO");
        en.insert(Tr::ScanningCategory, "Scanning:");
        es.insert(Tr::ScanningCategory, "Analizando:");
        en.insert(Tr::NoFilesFound, "No files found to delete");
        es.insert(Tr::NoFilesFound, "No se encontraron archivos que borrar");
        en.insert(Tr::Categories, "Categories");
        es.insert(Tr::Categories, "Categorías");
        en.insert(Tr::SelectAll, "Select All");
        es.insert(Tr::SelectAll, "Seleccionar todo");
        en.insert(Tr::DeselectAll, "Deselect All");
        es.insert(Tr::DeselectAll, "Quitar selección");
        en.insert(Tr::CleanSelection, "Clean Selection");
        es.insert(Tr::CleanSelection, "Limpiar selección");
        en.insert(Tr::CleaningProgress, "Cleaning…");
        es.insert(Tr::CleaningProgress, "Limpiando…");
        en.insert(Tr::FilesDeleted, "files deleted");
        es.insert(Tr::FilesDeleted, "archivos eliminados");
        en.insert(Tr::CleanupComplete, "Cleanup complete: ");
        es.insert(Tr::CleanupComplete, "Limpieza completada: ");
        en.insert(Tr::CleanupSkipped, " skipped (in use)");
        es.insert(Tr::CleanupSkipped, " en uso, omitidos");
        en.insert(Tr::CleanupErrors, "Failed to clean everything: ");
        es.insert(Tr::CleanupErrors, "No se pudo limpiar todo: ");
        en.insert(Tr::CleanupNothing, "Nothing to clean.");
        es.insert(Tr::CleanupNothing, "No había archivos que eliminar.");
        en.insert(Tr::CategoryIdle, "—");
        es.insert(Tr::CategoryIdle, "—");
        en.insert(Tr::CategoryScanning, "Scanning…");
        es.insert(Tr::CategoryScanning, "Analizando…");
        en.insert(Tr::CategoryCleaning, "Cleaning…");
        es.insert(Tr::CategoryCleaning, "Limpiando…");
        en.insert(Tr::CategoryReady, "Ready");
        es.insert(Tr::CategoryReady, "Listo");
        en.insert(Tr::CategorySize, "");
        es.insert(Tr::CategorySize, "");
        en.insert(Tr::CategoryFiles, "files");
        es.insert(Tr::CategoryFiles, "archivos");
        en.insert(Tr::CategorySkipped, "in use");
        es.insert(Tr::CategorySkipped, "en uso");
        en.insert(Tr::AdminRequired, "Admin");
        es.insert(Tr::AdminRequired, "Admin");
        en.insert(Tr::CleanupNote, "Categories with lock require administrator. Files in use are skipped automatically. Close browsers before cleaning their cache for best results.");
        es.insert(Tr::CleanupNote, "Las categorías con candado requieren administrador. Los archivos en uso se omiten automáticamente. Cierra los navegadores antes de limpiar su caché para obtener mejores resultados.");

        // Cleanup categories
        en.insert(Tr::CatUserTemp, "User Temporary Files");
        es.insert(Tr::CatUserTemp, "Archivos temporales del usuario");
        en.insert(
            Tr::CatUserTempDesc,
            "Temporary files from %TEMP% and user cache folders",
        );
        es.insert(
            Tr::CatUserTempDesc,
            "Archivos temporales de %TEMP% y carpetas de caché de usuario",
        );
        en.insert(Tr::CatWindowsTemp, "Windows Temporary Files");
        es.insert(Tr::CatWindowsTemp, "Archivos temporales del sistema");
        en.insert(
            Tr::CatWindowsTempDesc,
            "System temp folders (C:\\Windows\\Temp, etc.)",
        );
        es.insert(
            Tr::CatWindowsTempDesc,
            "Carpetas temporales del sistema (C:\\Windows\\Temp, etc.)",
        );
        en.insert(Tr::CatWindowsUpdate, "Windows Update Cache");
        es.insert(Tr::CatWindowsUpdate, "Caché de Windows Update");
        en.insert(
            Tr::CatWindowsUpdateDesc,
            "Downloaded update files that are no longer needed",
        );
        es.insert(
            Tr::CatWindowsUpdateDesc,
            "Archivos de actualizaciones descargadas que ya no se necesitan",
        );
        en.insert(Tr::CatPrefetch, "Prefetch Files");
        es.insert(Tr::CatPrefetch, "Archivos Prefetch");
        en.insert(
            Tr::CatPrefetchDesc,
            "Windows Prefetch traces (*.pf) — safe to remove",
        );
        es.insert(
            Tr::CatPrefetchDesc,
            "Rastros Prefetch de Windows (*.pf) — seguros de eliminar",
        );
        en.insert(Tr::CatRecycleBin, "Recycle Bin");
        es.insert(Tr::CatRecycleBin, "Papelera de reciclaje");
        en.insert(
            Tr::CatRecycleBinDesc,
            "Permanently delete files in the Recycle Bin",
        );
        es.insert(
            Tr::CatRecycleBinDesc,
            "Elimina definitivamente los archivos de la papelera",
        );
        en.insert(Tr::CatErrorReports, "Error Reports & Dumps");
        es.insert(Tr::CatErrorReports, "Informes de errores y volcados");
        en.insert(
            Tr::CatErrorReportsDesc,
            "WER reports, crash dumps, and minidumps",
        );
        es.insert(
            Tr::CatErrorReportsDesc,
            "Informes WER, volcados de memoria y minidumps",
        );
        en.insert(Tr::CatBrowserCache, "Browser Cache");
        es.insert(Tr::CatBrowserCache, "Caché de navegadores");
        en.insert(
            Tr::CatBrowserCacheDesc,
            "Cache, Code Cache, GPUCache from Edge, Chrome, Brave, Firefox, Opera, Vivaldi, Yandex",
        );
        es.insert(
            Tr::CatBrowserCacheDesc,
            "Caché, Code Cache, GPUCache de Edge, Chrome, Brave, Firefox, Opera, Vivaldi, Yandex",
        );
        en.insert(Tr::CatShaderCache, "Graphics Shader Cache");
        es.insert(Tr::CatShaderCache, "Caché de shaders gráficos");
        en.insert(
            Tr::CatShaderCacheDesc,
            "DirectX, NVIDIA, AMD, Intel shader caches",
        );
        es.insert(
            Tr::CatShaderCacheDesc,
            "Cachés de shaders DirectX, NVIDIA, AMD, Intel",
        );

        // Optimize
        en.insert(Tr::OptimizeTitle, "System Optimization");
        es.insert(Tr::OptimizeTitle, "Optimización del sistema");
        en.insert(
            Tr::OptimizeSubtitle,
            "Real Windows Registry tweaks with automatic backup. Everything is reversible.",
        );
        es.insert(
            Tr::OptimizeSubtitle,
            "Ajustes reales de Windows con copia de seguridad automática. Todo se puede revertir.",
        );
        en.insert(Tr::RestoreAll, "Restore All");
        es.insert(Tr::RestoreAll, "Restaurar todo");
        en.insert(Tr::RestoreAllConfirm, "This will restore original values for all active optimizations using backups. Tweaks without a backup will revert to Windows defaults.");
        es.insert(Tr::RestoreAllConfirm, "Se restaurarán los valores originales de todas las optimizaciones activas usando las copias de seguridad. Las que no tengan copia volverán a su valor predeterminado de Windows.");
        en.insert(
            Tr::RestoreAllConfirmAdmin,
            "System-wide optimizations will be skipped (require admin).",
        );
        es.insert(
            Tr::RestoreAllConfirmAdmin,
            "Las optimizaciones del sistema se omitirán (requieren administrador).",
        );
        en.insert(Tr::QuickProfiles, "Quick Profiles");
        es.insert(Tr::QuickProfiles, "Perfiles rápidos");
        en.insert(Tr::ProfilesDesc, "apply several related tweaks at once");
        es.insert(
            Tr::ProfilesDesc,
            "aplican varios ajustes relacionados de una vez",
        );
        en.insert(Tr::ProfileGaming, "Gaming");
        es.insert(Tr::ProfileGaming, "Gaming");
        en.insert(
            Tr::ProfileGamingDesc,
            "Disable Game DVR, enable Game Mode, disable mouse acceleration",
        );
        es.insert(
            Tr::ProfileGamingDesc,
            "Desactiva Game DVR, activa Modo Juego, desactiva aceleración del ratón",
        );
        en.insert(Tr::ProfilePrivacy, "Privacy");
        es.insert(Tr::ProfilePrivacy, "Privacidad");
        en.insert(Tr::ProfilePrivacyDesc, "Minimize telemetry, disable advertising ID, remove Start suggestions, disable Bing search in Start");
        es.insert(Tr::ProfilePrivacyDesc, "Minimiza telemetría, desactiva ID de publicidad, quita sugerencias del Inicio, desactiva búsqueda Bing en Inicio");
        en.insert(Tr::ProfileLight, "Light System");
        es.insert(Tr::ProfileLight, "Sistema ligero");
        en.insert(Tr::ProfileLightDesc, "Reduce UI animations, disable transparency, remove startup delay, don't reopen apps on boot");
        es.insert(Tr::ProfileLightDesc, "Reduce animaciones de UI, desactiva transparencias, elimina retraso de inicio, no reabre apps al arrancar");
        en.insert(Tr::Applied, "Applied");
        es.insert(Tr::Applied, "Aplicado");
        en.insert(Tr::ApplyProfile, "Apply Profile");
        es.insert(Tr::ApplyProfile, "Aplicar perfil");
        en.insert(Tr::ProfileApplied, "Profile Applied");
        es.insert(Tr::ProfileApplied, "Perfil aplicado");
        en.insert(Tr::PowerPlanTitle, "Power Plan");
        es.insert(Tr::PowerPlanTitle, "Plan de energía");
        en.insert(Tr::PowerPlanDesc, "Controls CPU performance and power consumption. Choose your preferred balance; applies instantly.");
        es.insert(Tr::PowerPlanDesc, "Controla el rendimiento y el consumo de la CPU. Elige el equilibrio que prefieras; se aplica al instante.");
        en.insert(Tr::PowerPlanActive, "Active:");
        es.insert(Tr::PowerPlanActive, "Activo:");
        en.insert(Tr::PowerPlanSaver, "Power Saver");
        es.insert(Tr::PowerPlanSaver, "Ahorro");
        en.insert(Tr::PowerPlanBalanced, "Balanced");
        es.insert(Tr::PowerPlanBalanced, "Equilibrado");
        en.insert(Tr::PowerPlanHigh, "High Performance");
        es.insert(Tr::PowerPlanHigh, "Alto rendimiento");
        en.insert(Tr::PowerPlanUltimate, "Ultimate Performance");
        es.insert(Tr::PowerPlanUltimate, "Máximo rendimiento");
        en.insert(Tr::PowerPlanNote, "Ultimate Performance may not exist on all Windows editions: if missing, Pulse creates a copy and activates it.");
        es.insert(Tr::PowerPlanNote, "Máximo rendimiento no existe por defecto en todas las ediciones de Windows: si falta, Pulse crea una copia del plan y la activa.");
        en.insert(Tr::SystemTweaks, "System Tweaks");
        es.insert(Tr::SystemTweaks, "Ajustes del sistema");
        en.insert(Tr::SystemTweaksAdmin, "Running as administrator");
        es.insert(Tr::SystemTweaksAdmin, "Ejecutando como administrador");
        en.insert(Tr::FilterAll, "All");
        es.insert(Tr::FilterAll, "Todos");
        en.insert(Tr::FilterGaming, "Gaming");
        es.insert(Tr::FilterGaming, "Juegos");
        en.insert(Tr::FilterPrivacy, "Privacy");
        es.insert(Tr::FilterPrivacy, "Privacidad");
        en.insert(Tr::FilterInterface, "Interface");
        es.insert(Tr::FilterInterface, "Interfaz");
        en.insert(Tr::FilterNetwork, "Network");
        es.insert(Tr::FilterNetwork, "Red");
        en.insert(Tr::StatusActive, "Active");
        es.insert(Tr::StatusActive, "Activo");
        en.insert(Tr::StatusPartial, "Partial");
        es.insert(Tr::StatusPartial, "Parcial");
        en.insert(Tr::StatusInactive, "Inactive");
        es.insert(Tr::StatusInactive, "Inactivo");
        en.insert(Tr::RiskLow, "Low Risk");
        es.insert(Tr::RiskLow, "Riesgo bajo");
        en.insert(Tr::RiskMedium, "Medium Risk");
        es.insert(Tr::RiskMedium, "Riesgo medio");
        en.insert(Tr::AdminNeeded, "Requires Admin");
        es.insert(Tr::AdminNeeded, "Requiere admin");
        en.insert(
            Tr::BackupCount,
            "Original values saved in backups.json. Disabling a tweak restores its original value.",
        );
        es.insert(Tr::BackupCount, "Cada valor original se guarda en backups.json antes de modificarse. Al desactivar un ajuste se restaura su valor original.");

        // Tweaks
        en.insert(Tr::TweakGameDvr, "Disable Game DVR (background recording)");
        es.insert(
            Tr::TweakGameDvr,
            "Desactivar Game DVR (grabación en segundo plano)",
        );
        en.insert(
            Tr::TweakGameDvrDesc,
            "Stops Windows from recording gameplay in the background, saving CPU/GPU resources.",
        );
        es.insert(
            Tr::TweakGameDvrDesc,
            "Evita que Windows grabe partidas en segundo plano, ahorrando recursos de CPU/GPU.",
        );
        en.insert(
            Tr::TweakGameDvrNote,
            "Requires Windows 10 1709+. Game Bar can still be opened manually (Win+G).",
        );
        es.insert(
            Tr::TweakGameDvrNote,
            "Requiere Windows 10 1709+. La Game Bar se puede abrir manualmente (Win+G).",
        );
        en.insert(Tr::TweakGameMode, "Enable Windows Game Mode");
        es.insert(Tr::TweakGameMode, "Activar Modo Juego de Windows");
        en.insert(
            Tr::TweakGameModeDesc,
            "Prioritizes CPU/GPU resources for the foreground game.",
        );
        es.insert(
            Tr::TweakGameModeDesc,
            "Prioriza recursos de CPU/GPU para el juego en primer plano.",
        );
        en.insert(
            Tr::TweakGameModeNote,
            "May slightly reduce background task performance while gaming.",
        );
        es.insert(
            Tr::TweakGameModeNote,
            "Puede reducir ligeramente el rendimiento de tareas en segundo plano mientras juegas.",
        );
        en.insert(Tr::TweakMouseAccel, "Disable Mouse Acceleration");
        es.insert(Tr::TweakMouseAccel, "Desactivar aceleración del ratón");
        en.insert(
            Tr::TweakMouseAccelDesc,
            "Makes mouse movement linear (1:1) for consistent aim in games.",
        );
        es.insert(
            Tr::TweakMouseAccelDesc,
            "Hace el movimiento del ratón lineal (1:1) para puntería consistente en juegos.",
        );
        en.insert(
            Tr::TweakMouseAccelNote,
            "Equivalent to 'Enhance pointer precision' OFF in Control Panel.",
        );
        es.insert(
            Tr::TweakMouseAccelNote,
            "Equivale a 'Mejorar precisión del puntero' DESACTIVADO en Panel de control.",
        );
        en.insert(
            Tr::TweakGpuScheduling,
            "Hardware-Accelerated GPU Scheduling (HAGS)",
        );
        es.insert(
            Tr::TweakGpuScheduling,
            "Programación de GPU por hardware (HAGS)",
        );
        en.insert(
            Tr::TweakGpuSchedulingDesc,
            "Offloads high-priority GPU scheduling to a dedicated GPU scheduler, reducing latency.",
        );
        es.insert(Tr::TweakGpuSchedulingDesc, "Descarga la planificación de GPU de alta prioridad a un planificador dedicado, reduciendo latencia.");
        en.insert(Tr::TweakGpuSchedulingNote, "Requires supported GPU/driver (NVIDIA 1000+, AMD 5000+, Intel Xe). May cause issues on older hardware.");
        es.insert(Tr::TweakGpuSchedulingNote, "Requiere GPU/driver compatible (NVIDIA 1000+, AMD 5000+, Intel Xe). Puede causar problemas en hardware antiguo.");
        en.insert(Tr::TweakPrioritySep, "Foreground CPU Priority Boost");
        es.insert(
            Tr::TweakPrioritySep,
            "Prioridad de CPU para el primer plano",
        );
        en.insert(
            Tr::TweakPrioritySepDesc,
            "Gives the active window a higher CPU scheduling priority.",
        );
        es.insert(
            Tr::TweakPrioritySepDesc,
            "Da a la ventana activa una prioridad de planificación de CPU más alta.",
        );
        en.insert(
            Tr::TweakPrioritySepNote,
            "Standard Windows behavior. 'Maximum' may starve background services.",
        );
        es.insert(Tr::TweakPrioritySepNote, "Comportamiento estándar de Windows. 'Máximo' puede dejar sin CPU a servicios en segundo plano.");
        en.insert(Tr::TweakTelemetry, "Minimize Telemetry");
        es.insert(Tr::TweakTelemetry, "Telemetría al mínimo");
        en.insert(
            Tr::TweakTelemetryDesc,
            "Sets telemetry to 'Security' level (minimum allowed) and disables related services.",
        );
        es.insert(Tr::TweakTelemetryDesc, "Establece la telemetría en nivel 'Seguridad' (mínimo permitido) y desactiva servicios relacionados.");
        en.insert(
            Tr::TweakTelemetryNote,
            "Does not fully block telemetry; Windows still sends basic diagnostic data.",
        );
        es.insert(Tr::TweakTelemetryNote, "No bloquea completamente la telemetría; Windows sigue enviando datos de diagnóstico básicos.");
        en.insert(
            Tr::TweakAdId,
            "Disable Advertising ID & Personalized Experiences",
        );
        es.insert(
            Tr::TweakAdId,
            "Desactivar ID de publicidad y experiencias personalizadas",
        );
        en.insert(
            Tr::TweakAdIdDesc,
            "Turns off the per-user advertising ID and tailored suggestions.",
        );
        es.insert(
            Tr::TweakAdIdDesc,
            "Desactiva el ID de publicidad por usuario y las sugerencias personalizadas.",
        );
        en.insert(
            Tr::TweakAdIdNote,
            "Apps can still track via other means; this only disables the system Advertising ID.",
        );
        es.insert(Tr::TweakAdIdNote, "Las apps pueden rastrear por otros medios; esto solo desactiva el Advertising ID del sistema.");
        en.insert(
            Tr::TweakStartSuggestions,
            "Remove Start Menu Suggestions & Promoted Apps",
        );
        es.insert(
            Tr::TweakStartSuggestions,
            "Quitar sugerencias y apps promocionadas del Inicio",
        );
        en.insert(
            Tr::TweakStartSuggestionsDesc,
            "Disables recommended apps, tips, and promoted content in the Start menu.",
        );
        es.insert(
            Tr::TweakStartSuggestionsDesc,
            "Desactiva apps recomendadas, consejos y contenido promocionado en el menú Inicio.",
        );
        en.insert(Tr::TweakStartSuggestionsNote, "Includes disabling 'Show suggestions occasionally in Start' and 'Show most used apps'.");
        es.insert(Tr::TweakStartSuggestionsNote, "Incluye desactivar 'Mostrar sugerencias de vez en cuando en Inicio' y 'Mostrar apps más usadas'.");
        en.insert(Tr::TweakBingSearch, "Disable Bing Web Search in Start");
        es.insert(
            Tr::TweakBingSearch,
            "Desactivar búsqueda web (Bing) en Inicio",
        );
        en.insert(
            Tr::TweakBingSearchDesc,
            "Prevents Start menu from sending queries to Bing and showing web results.",
        );
        es.insert(
            Tr::TweakBingSearchDesc,
            "Evita que el menú Inicio envíe consultas a Bing y muestre resultados web.",
        );
        en.insert(
            Tr::TweakBingSearchNote,
            "Local file/app search still works normally.",
        );
        es.insert(
            Tr::TweakBingSearchNote,
            "La búsqueda local de archivos/apps sigue funcionando normalmente.",
        );
        en.insert(Tr::TweakRestartApps, "Don't Reopen Apps on Restart");
        es.insert(
            Tr::TweakRestartApps,
            "No reabrir apps al reiniciar el equipo",
        );
        en.insert(Tr::TweakRestartAppsDesc, "Stops Windows from automatically restarting apps from the previous session after a reboot.");
        es.insert(Tr::TweakRestartAppsDesc, "Evita que Windows reinicie automáticamente las apps de la sesión anterior tras un reinicio.");
        en.insert(
            Tr::TweakRestartAppsNote,
            "Equivalent to 'Use my sign-in info to automatically finish setting up my device' OFF.",
        );
        es.insert(Tr::TweakRestartAppsNote, "Equivale a 'Usar mi información de inicio de sesión para terminar de configurar' DESACTIVADO.");
        en.insert(Tr::TweakUiAnimations, "Reduce Window & Menu Animations");
        es.insert(
            Tr::TweakUiAnimations,
            "Reducir animaciones de ventanas y menús",
        );
        en.insert(
            Tr::TweakUiAnimationsDesc,
            "Disables most UI animations (minimize/maximize, fade, slide) for a snappier feel.",
        );
        es.insert(Tr::TweakUiAnimationsDesc, "Desactiva la mayoría de animaciones de UI (minimizar/maximizar, fundido, deslizar) para mayor fluidez.");
        en.insert(
            Tr::TweakUiAnimationsNote,
            "Some animations (e.g., taskbar thumbnails) are controlled separately by DWM.",
        );
        es.insert(Tr::TweakUiAnimationsNote, "Algunas animaciones (p. ej., miniaturas de la barra de tareas) las controla DWM por separado.");
        en.insert(Tr::TweakTransparency, "Disable Window Transparency");
        es.insert(
            Tr::TweakTransparency,
            "Desactivar transparencias de Windows",
        );
        en.insert(
            Tr::TweakTransparencyDesc,
            "Turns off acrylic/blur effects on Start, taskbar, and notification center.",
        );
        es.insert(Tr::TweakTransparencyDesc, "Desactiva efectos acrílicos/desenfoque en Inicio, barra de tareas y centro de notificaciones.");
        en.insert(
            Tr::TweakTransparencyNote,
            "May improve performance on integrated graphics or older GPUs.",
        );
        es.insert(
            Tr::TweakTransparencyNote,
            "Puede mejorar rendimiento en gráficas integradas o GPUs antiguas.",
        );
        en.insert(Tr::TweakStartupDelay, "Remove Startup App Delay");
        es.insert(
            Tr::TweakStartupDelay,
            "Eliminar el retraso de las apps de inicio",
        );
        en.insert(
            Tr::TweakStartupDelayDesc,
            "Sets the startup delay for Store apps to 0, so they launch immediately after login.",
        );
        es.insert(Tr::TweakStartupDelayDesc, "Establece el retraso de inicio de apps de la Tienda a 0, para que se abran al instante tras el login.");
        en.insert(
            Tr::TweakStartupDelayNote,
            "Only affects UWP/Store apps; classic Win32 startup entries are unaffected.",
        );
        es.insert(
            Tr::TweakStartupDelayNote,
            "Solo afecta a apps UWP/Store; las entradas de inicio Win32 clásicas no cambian.",
        );
        en.insert(
            Tr::TweakTcpNodelay,
            "Reduce TCP Latency (Disable Nagle's Algorithm)",
        );
        es.insert(
            Tr::TweakTcpNodelay,
            "Reducir latencia TCP (desactivar algoritmo de Nagle)",
        );
        en.insert(Tr::TweakTcpNodelayDesc, "Enables TCP_NODELAY on all interfaces, sending small packets immediately instead of buffering.");
        es.insert(Tr::TweakTcpNodelayDesc, "Activa TCP_NODELAY en todas las interfaces, enviando paquetes pequeños al instante en lugar de bufferizarlos.");
        en.insert(Tr::TweakTcpNodelayNote, "Can increase network overhead on high-latency links; usually beneficial for gaming/SSH.");
        es.insert(Tr::TweakTcpNodelayNote, "Puede aumentar sobrecarga de red en enlaces de alta latencia; suele beneficiar a gaming/SSH.");

        // Startup
        en.insert(Tr::StartupTitle, "Startup Programs");
        es.insert(Tr::StartupTitle, "Programas de inicio");
        en.insert(
            Tr::StartupSubtitle,
            "Choose which applications start automatically when you turn on the computer.",
        );
        es.insert(
            Tr::StartupSubtitle,
            "Elige qué aplicaciones se abren automáticamente al encender el equipo.",
        );
        en.insert(Tr::Reload, "Reload");
        es.insert(Tr::Reload, "Actualizar");
        en.insert(Tr::EnabledCount, "enabled");
        es.insert(Tr::EnabledCount, "activados");
        en.insert(Tr::DisabledCount, "disabled");
        es.insert(Tr::DisabledCount, "desactivados");
        en.insert(Tr::TotalCount, "total");
        es.insert(Tr::TotalCount, "en total");
        en.insert(Tr::SearchPlaceholder, "Search program or command…");
        es.insert(Tr::SearchPlaceholder, "Buscar programa o comando…");
        en.insert(Tr::AdminBannerStartup, "System programs (HKLM) are locked. Restart Pulse as administrator to enable or disable them.");
        es.insert(Tr::AdminBannerStartup, "Los programas del sistema (HKLM) aparecen bloqueados. Reinicia Pulse como administrador para activarlos o desactivarlos.");
        en.insert(Tr::NoStartupItems, "No startup programs");
        es.insert(Tr::NoStartupItems, "Sin programas de inicio");
        en.insert(
            Tr::NoStartupItemsMsg,
            "No applications were found that start with Windows.",
        );
        es.insert(
            Tr::NoStartupItemsMsg,
            "No se encontraron aplicaciones que se inicien con Windows.",
        );
        en.insert(Tr::NoSearchResults, "No results");
        es.insert(Tr::NoSearchResults, "Sin resultados");
        en.insert(Tr::NoSearchResultsMsg, "No programs match your search.");
        es.insert(
            Tr::NoSearchResultsMsg,
            "Ningún programa coincide con tu búsqueda.",
        );
        en.insert(Tr::StateEnabled, "Enabled");
        es.insert(Tr::StateEnabled, "Activado");
        en.insert(Tr::StateDisabled, "Disabled");
        es.insert(Tr::StateDisabled, "Desactivado");
        en.insert(Tr::StateRequiresAdmin, "Requires Admin");
        es.insert(Tr::StateRequiresAdmin, "Requiere admin");
        en.insert(
            Tr::ToggleTooltipAdmin,
            "This is a system program. Requires administrator privileges.",
        );
        es.insert(
            Tr::ToggleTooltipAdmin,
            "Este programa es del sistema. Requiere permisos de administrador.",
        );
        en.insert(Tr::StartupNote, "Uses the same mechanism as Windows Task Manager (StartupApproved). Changes apply on next sign-in and can be reverted anytime.");
        es.insert(Tr::StartupNote, "Se usa el mismo mecanismo que el Administrador de tareas de Windows (StartupApproved). Los cambios se aplican en el próximo inicio de sesión y puedes revertirlos cuando quieras.");

        // Processes
        en.insert(Tr::ProcessesTitle, "Processes");
        es.insert(Tr::ProcessesTitle, "Procesos");
        en.insert(
            Tr::ProcessesSubtitle,
            "Monitor and terminate applications consuming CPU or memory.",
        );
        es.insert(
            Tr::ProcessesSubtitle,
            "Supervisa y finaliza aplicaciones que consumen CPU o memoria.",
        );
        en.insert(Tr::ProcessCount, "processes");
        es.insert(Tr::ProcessCount, "procesos");
        en.insert(Tr::SearchProcesses, "Search by name or PID…");
        es.insert(Tr::SearchProcesses, "Buscar por nombre o PID…");
        en.insert(Tr::SortBy, "Sort:");
        es.insert(Tr::SortBy, "Ordenar:");
        en.insert(Tr::SortName, "Name");
        es.insert(Tr::SortName, "Nombre");
        en.insert(Tr::SortCpu, "CPU");
        es.insert(Tr::SortCpu, "CPU");
        en.insert(Tr::SortMem, "Memory");
        es.insert(Tr::SortMem, "Memoria");
        en.insert(Tr::ShowingOf, "Showing");
        es.insert(Tr::ShowingOf, "Mostrando");
        en.insert(Tr::CpuTotal, "Total CPU");
        es.insert(Tr::CpuTotal, "CPU acumulada");
        en.insert(Tr::MemTotal, "Total Memory");
        es.insert(Tr::MemTotal, "Memoria");
        en.insert(Tr::NoProcessResults, "No matching processes");
        es.insert(Tr::NoProcessResults, "Sin procesos que coincidan");
        en.insert(Tr::Pid, "PID");
        es.insert(Tr::Pid, "PID");
        en.insert(Tr::Cpu, "CPU");
        es.insert(Tr::Cpu, "CPU");
        en.insert(Tr::Memory, "MEMORY");
        es.insert(Tr::Memory, "MEMORIA");
        en.insert(Tr::Action, "ACTION");
        es.insert(Tr::Action, "ACCIÓN");
        en.insert(Tr::KillProcess, "End Process");
        es.insert(Tr::KillProcess, "Finalizar");
        en.insert(Tr::KillConfirmTitle, "End Process");
        es.insert(Tr::KillConfirmTitle, "Finalizar proceso");
        en.insert(Tr::KillConfirmMsg, "This will terminate the process '{}' (PID {}). Any unsaved data will be lost.\n\nIf the process belongs to another user or the system, you'll need to run Pulse as administrator.");
        es.insert(Tr::KillConfirmMsg, "Se finalizará el proceso «{}» (PID {}). Si tiene datos sin guardar, se perderán.\n\nSi el proceso pertenece a otro usuario o al sistema, necesitarás ejecutar Pulse como administrador.");
        en.insert(Tr::KillConfirmBtn, "End Process");
        es.insert(Tr::KillConfirmBtn, "Finalizar proceso");
        en.insert(Tr::Protected, "Protected");
        es.insert(Tr::Protected, "Protegido");

        // Network
        en.insert(Tr::NetworkTitle, "Network & DNS");
        es.insert(Tr::NetworkTitle, "Red y DNS");
        en.insert(
            Tr::NetworkSubtitle,
            "Pick fast DNS servers and measure their real latency from your connection.",
        );
        es.insert(
            Tr::NetworkSubtitle,
            "Elige servidores DNS rápidos y mide su latencia real desde tu conexión.",
        );
        en.insert(Tr::FlushDns, "Flush DNS Cache");
        es.insert(Tr::FlushDns, "Vaciar caché DNS");
        en.insert(Tr::RefreshAdapters, "Refresh");
        es.insert(Tr::RefreshAdapters, "Actualizar");
        en.insert(Tr::AdminBannerNetwork, "Changing DNS requires administrator privileges. You can flush DNS cache and measure latencies without them.");
        es.insert(Tr::AdminBannerNetwork, "Cambiar el DNS requiere permisos de administrador. Puedes vaciar la caché DNS y medir latencias sin ellos.");
        en.insert(Tr::AdaptersConnected, "connected");
        es.insert(Tr::AdaptersConnected, "conectados");
        en.insert(Tr::AdaptersLoading, "Scanning…");
        es.insert(Tr::AdaptersLoading, "Buscando…");
        en.insert(Tr::NoAdapters, "No network adapters found");
        es.insert(Tr::NoAdapters, "Sin adaptadores conectados");
        en.insert(
            Tr::NoAdaptersDesc,
            "No active physical adapters detected. Connect a cable or Wi-Fi and click Refresh.",
        );
        es.insert(Tr::NoAdaptersDesc, "No se encontraron adaptadores físicos activos. Conecta un cable o Wi-Fi y pulsa Actualizar.");
        en.insert(Tr::AdapterConnected, "Connected");
        es.insert(Tr::AdapterConnected, "Conectado");
        en.insert(Tr::Ipv4, "IPv4");
        es.insert(Tr::Ipv4, "IPv4");
        en.insert(Tr::DnsLabel, "DNS");
        es.insert(Tr::DnsLabel, "DNS");
        en.insert(Tr::DnsAuto, "Automatic (DHCP)");
        es.insert(Tr::DnsAuto, "Automático (DHCP)");
        en.insert(Tr::DnsCustom, "Custom DNS");
        es.insert(Tr::DnsCustom, "DNS personalizado");
        en.insert(Tr::DnsPresetLabel, "DNS SERVER");
        es.insert(Tr::DnsPresetLabel, "SERVIDOR DNS");
        en.insert(
            Tr::DnsAutoTooltip,
            "Windows obtains DNS servers automatically from your router or ISP.",
        );
        es.insert(
            Tr::DnsAutoTooltip,
            "Windows obtiene los servidores DNS automáticamente de tu router o proveedor.",
        );
        en.insert(Tr::DnsApply, "Apply");
        es.insert(Tr::DnsApply, "Aplicar");
        en.insert(Tr::DnsApplying, "Applying DNS…");
        es.insert(Tr::DnsApplying, "Aplicando DNS…");
        en.insert(Tr::DnsFlushSuccess, "DNS cache flushed successfully.");
        es.insert(Tr::DnsFlushSuccess, "Caché DNS vaciada correctamente.");
        en.insert(Tr::DnsFlushError, "Failed to flush DNS cache: ");
        es.insert(Tr::DnsFlushError, "No se pudo vaciar la caché DNS: ");
        en.insert(Tr::DnsBenchTitle, "DNS Latency");
        es.insert(Tr::DnsBenchTitle, "Latencia de DNS");
        en.insert(Tr::DnsBenchDesc, "Resolves a test domain with each provider from your connection. Lower latency means faster initial web page response.");
        es.insert(Tr::DnsBenchDesc, "Resuelve un dominio de prueba con cada proveedor desde tu conexión. Cuanto menor sea la latencia, más rápida será la respuesta inicial de las webs.");
        en.insert(Tr::DnsBenchBtn, "Measure Latency");
        es.insert(Tr::DnsBenchBtn, "Medir latencia");
        en.insert(
            Tr::DnsBenchRunning,
            "Measuring latency for 4 DNS providers… (may take a few seconds)",
        );
        es.insert(
            Tr::DnsBenchRunning,
            "Midiendo latencia de 4 proveedores DNS… (puede tardar unos segundos)",
        );
        en.insert(Tr::DnsBenchResult, "ms");
        es.insert(Tr::DnsBenchResult, "ms");
        en.insert(Tr::DnsBenchBest, "Fastest from your connection: {} ({} ms)");
        es.insert(
            Tr::DnsBenchBest,
            "El proveedor más rápido desde tu conexión es {} ({} ms)",
        );
        en.insert(Tr::DnsBenchNoResponse, "No response");
        es.insert(Tr::DnsBenchNoResponse, "Sin respuesta");
        en.insert(Tr::DnsBenchNote, "Faster DNS doesn't increase your connection speed, but reduces the wait when opening pages. Test uses real A queries to www.microsoft.com.");
        es.insert(Tr::DnsBenchNote, "Un DNS más rápido no aumenta la velocidad de tu conexión, pero reduce el tiempo de espera al abrir páginas. La prueba usa consultas A reales a www.microsoft.com.");

        en.insert(Tr::PingTitle, "Ping (ICMP)");
        es.insert(Tr::PingTitle, "Ping (ICMP)");
        en.insert(Tr::PingDesc, "Sends ICMP echo requests to each DNS server to measure real network round-trip latency.");
        es.insert(Tr::PingDesc, "Envía solicitudes de eco ICMP a cada servidor DNS para medir la latencia de ida y vuelta real de la red.");
        en.insert(Tr::PingBtn, "Measure Ping");
        es.insert(Tr::PingBtn, "Medir ping");
        en.insert(
            Tr::PingRunning,
            "Measuring ping to 4 DNS servers… (may take a few seconds)",
        );
        es.insert(
            Tr::PingRunning,
            "Midiendo ping a 4 servidores DNS… (puede tardar unos segundos)",
        );
        en.insert(Tr::PingResult, "ms");
        es.insert(Tr::PingResult, "ms");
        en.insert(Tr::PingBest, "Fastest ping from your connection: {} ({} ms)");
        es.insert(
            Tr::PingBest,
            "El ping más rápido desde tu conexión es {} ({} ms)",
        );
        en.insert(Tr::PingNoResponse, "No response");
        es.insert(Tr::PingNoResponse, "Sin respuesta");
        en.insert(Tr::PingNote, "Ping measures actual network latency, not DNS resolution. Some servers block ICMP and will show no response.");
        es.insert(Tr::PingNote, "El ping mide la latencia real de la red, no la resolución de DNS. Algunos servidores bloquean ICMP y mostrarán sin respuesta.");

        // Juego / Modo Juego
        en.insert(Tr::NavGaming, "Gaming");
        es.insert(Tr::NavGaming, "Juego");

        en.insert(Tr::GamingTitle, "Game Mode");
        es.insert(Tr::GamingTitle, "Modo Juego");
        en.insert(
            Tr::GamingSubtitle,
            "Optimize your system while gaming and restore everything when you finish.",
        );
        es.insert(
            Tr::GamingSubtitle,
            "Optimiza tu sistema al jugar y restaura todo al terminar.",
        );

        en.insert(Tr::GamingMode, "Game Mode");
        es.insert(Tr::GamingMode, "Modo Juego");
        en.insert(
            Tr::GamingModeDesc,
            "Applies a temporary boost when a game is detected and undoes it when it closes.",
        );
        es.insert(
            Tr::GamingModeDesc,
            "Aplica un boost temporal al detectar un juego y lo deshace al cerrarlo.",
        );
        en.insert(Tr::GamingAutoBoost, "Auto-boost");
        es.insert(Tr::GamingAutoBoost, "Auto-boost");
        en.insert(
            Tr::GamingAutoBoostDesc,
            "Automatically detects when you start a game and applies/restores the boost.",
        );
        es.insert(
            Tr::GamingAutoBoostDesc,
            "Detecta automáticamente cuando inicias un juego y aplica/restaura el boost.",
        );
        en.insert(Tr::GamingBoostBtn, "Activate boost");
        es.insert(Tr::GamingBoostBtn, "Activar boost");
        en.insert(Tr::GamingStopBtn, "Stop and restore");
        es.insert(Tr::GamingStopBtn, "Detener y restaurar");
        en.insert(Tr::GamingBoostActive, "Boost active for:");
        es.insert(Tr::GamingBoostActive, "Boost activo para:");
        en.insert(Tr::GamingSessionEnded, "Session ended:");
        es.insert(Tr::GamingSessionEnded, "Sesión terminada:");
        en.insert(Tr::GamingStatus, "Status");
        es.insert(Tr::GamingStatus, "Estado");
        en.insert(Tr::GamingStatusActive, "Active");
        es.insert(Tr::GamingStatusActive, "Activo");
        en.insert(Tr::GamingStatusInactive, "Inactive");
        es.insert(Tr::GamingStatusInactive, "Inactivo");
        en.insert(Tr::GamingAppliedActions, "Actions applied");
        es.insert(Tr::GamingAppliedActions, "Acciones aplicadas");
        en.insert(Tr::GamingPowerPlan, "Power plan");
        es.insert(Tr::GamingPowerPlan, "Plan de energía");
        en.insert(
            Tr::GamingPowerPlanDesc,
            "Sets High / Ultimate Performance during the session.",
        );
        es.insert(
            Tr::GamingPowerPlanDesc,
            "Pone Alto rendimiento / Máximo rendimiento durante la sesión.",
        );
        en.insert(Tr::GamingPriority, "Process priority");
        es.insert(Tr::GamingPriority, "Prioridad del proceso");
        en.insert(
            Tr::GamingPriorityDesc,
            "Gives CPU priority to the game process.",
        );
        es.insert(
            Tr::GamingPriorityDesc,
            "Da prioridad alta a la CPU del proceso del juego.",
        );
        en.insert(Tr::GamingAffinity, "CPU affinity");
        es.insert(Tr::GamingAffinity, "Afinidad de CPU");
        en.insert(
            Tr::GamingAffinityDesc,
            "Limits the game to the selected CPU cores.",
        );
        es.insert(
            Tr::GamingAffinityDesc,
            "Limita el juego a los núcleos seleccionados.",
        );
        en.insert(Tr::GamingPurgeStandby, "Purge standby memory");
        es.insert(Tr::GamingPurgeStandby, "Liberar memoria en espera");
        en.insert(
            Tr::GamingPurgeStandbyDesc,
            "Purges the standby list of RAM.",
        );
        es.insert(
            Tr::GamingPurgeStandbyDesc,
            "Purga la lista en standby de la memoria RAM (requiere admin).",
        );
        en.insert(Tr::GamingMuteNotifications, "Mute notifications");
        es.insert(Tr::GamingMuteNotifications, "Silenciar notificaciones");
        en.insert(
            Tr::GamingMuteNotificationsDesc,
            "Disables Windows toasts during the session.",
        );
        es.insert(
            Tr::GamingMuteNotificationsDesc,
            "Desactiva las notificaciones emergentes de Windows durante la sesión.",
        );
        en.insert(Tr::GamingPauseUpdates, "Pause Windows Update");
        es.insert(Tr::GamingPauseUpdates, "Pausar Windows Update");
        en.insert(
            Tr::GamingPauseUpdatesDesc,
            "Stops wuauserv while you play (requires admin).",
        );
        es.insert(
            Tr::GamingPauseUpdatesDesc,
            "Detiene wuauserv mientras juegas (requiere admin).",
        );
        en.insert(Tr::GamingSuspendBg, "Suspend background apps");
        es.insert(Tr::GamingSuspendBg, "Suspender apps de fondo");
        en.insert(
            Tr::GamingSuspendBgDesc,
            "Suspends configured apps and resumes them when the session ends.",
        );
        es.insert(
            Tr::GamingSuspendBgDesc,
            "Suspende apps configuradas y las reanuda al terminar la sesión.",
        );
        en.insert(Tr::GamingTimerResolution, "Timer resolution 0.5 ms");
        es.insert(Tr::GamingTimerResolution, "Temporizador 0.5 ms");
        en.insert(
            Tr::GamingTimerResolutionDesc,
            "Reduces system timer latency.",
        );
        es.insert(
            Tr::GamingTimerResolutionDesc,
            "Reduce la latencia del temporizador del sistema.",
        );

        en.insert(Tr::GamingMyGames, "My games");
        es.insert(Tr::GamingMyGames, "Mis juegos");
        en.insert(
            Tr::GamingMyGamesSubtitle,
            "Games detected and added manually.",
        );
        es.insert(
            Tr::GamingMyGamesSubtitle,
            "Juegos detectados y añadidos manualmente.",
        );
        en.insert(Tr::GamingAddGame, "Add game");
        es.insert(Tr::GamingAddGame, "Agregar juego");
        en.insert(
            Tr::GamingAddGameDesc,
            "Detects Steam/Epic games or choose a .exe manually.",
        );
        es.insert(
            Tr::GamingAddGameDesc,
            "Detecta juegos de Steam/Epic o elige un .exe manualmente.",
        );
        en.insert(Tr::GamingManualExe, "Choose .exe...");
        es.insert(Tr::GamingManualExe, "Elegir .exe...");
        en.insert(Tr::GamingManualExeDesc, "Select the game executable.");
        es.insert(
            Tr::GamingManualExeDesc,
            "Selecciona el ejecutable del juego.",
        );
        en.insert(Tr::GamingSource, "Source");
        es.insert(Tr::GamingSource, "Origen");
        en.insert(Tr::GamingSourceSteam, "Steam");
        es.insert(Tr::GamingSourceSteam, "Steam");
        en.insert(Tr::GamingSourceEpic, "Epic Games");
        es.insert(Tr::GamingSourceEpic, "Epic Games");
        en.insert(Tr::GamingSourceManual, "Manual");
        es.insert(Tr::GamingSourceManual, "Manual");
        en.insert(Tr::GamingEnabled, "Enabled");
        es.insert(Tr::GamingEnabled, "Activado");
        en.insert(Tr::GamingLaunch, "Launch");
        es.insert(Tr::GamingLaunch, "Lanzar");
        en.insert(Tr::GamingEditProfile, "Edit profile");
        es.insert(Tr::GamingEditProfile, "Perfil");
        en.insert(Tr::GamingRemove, "Remove");
        es.insert(Tr::GamingRemove, "Quitar");
        en.insert(Tr::GamingRemoveConfirm, "Remove this game from the list?");
        es.insert(Tr::GamingRemoveConfirm, "¿Quitar este juego de la lista?");
        en.insert(Tr::GamingRescan, "Re-detect");
        es.insert(Tr::GamingRescan, "Re-detectar");
        en.insert(
            Tr::GamingRescanDesc,
            "Search again for installed games on Steam/Epic.",
        );
        es.insert(
            Tr::GamingRescanDesc,
            "Busca de nuevo juegos instalados en Steam/Epic.",
        );
        en.insert(Tr::GamingIgnored, "Ignored games");
        es.insert(Tr::GamingIgnored, "Juegos ignorados");
        en.insert(Tr::GamingRestoreRemoved, "Restore all ignored");
        es.insert(Tr::GamingRestoreRemoved, "Restaurar todos los ignorados");
        en.insert(Tr::GamingNoGames, "No games added");
        es.insert(Tr::GamingNoGames, "No hay juegos añadidos");
        en.insert(Tr::GamingNoGamesDesc, "Add a game or click Re-detect.");
        es.insert(
            Tr::GamingNoGamesDesc,
            "Agrega un juego o haz clic en Re-detectar.",
        );
        en.insert(Tr::GamingLastSession, "Last session");
        es.insert(Tr::GamingLastSession, "Última sesión");
        en.insert(
            Tr::GamingLastSessionDesc,
            "Game, duration, and actions applied.",
        );
        es.insert(
            Tr::GamingLastSessionDesc,
            "Juego, duración y acciones aplicadas.",
        );
        en.insert(Tr::GamingDuration, "{} min");
        es.insert(Tr::GamingDuration, "{} min");
        en.insert(Tr::GamingActionsApplied, "{} actions");
        es.insert(Tr::GamingActionsApplied, "{} acciones");
        en.insert(Tr::GamingAdminRequired, "Administrator required");
        es.insert(Tr::GamingAdminRequired, "Se requiere administrador");
        en.insert(Tr::GamingAdminRequiredDesc, "Some actions (power plan, Windows Update, standby memory) require Pulse to run as administrator.");
        es.insert(Tr::GamingAdminRequiredDesc, "Algunas acciones (plan de energía, Windows Update, memoria en espera) requieren que Pulse se ejecute como administrador.");

        en.insert(Tr::GamingBgApps, "Background apps");
        es.insert(Tr::GamingBgApps, "Apps en segundo plano");
        en.insert(
            Tr::GamingBgAppsDesc,
            "Choose which apps to suspend during boost and resume when it ends.",
        );
        es.insert(
            Tr::GamingBgAppsDesc,
            "Elige qué apps suspender durante el boost y reanudar al terminar.",
        );
        en.insert(Tr::GamingBgAppDefaultOn, "enabled by default");
        es.insert(Tr::GamingBgAppDefaultOn, "activada por defecto");
        en.insert(Tr::GamingBgAppDefaultOff, "disabled by default");
        es.insert(Tr::GamingBgAppDefaultOff, "desactivada por defecto");
        en.insert(
            Tr::GamingRecovered,
            "Previous game boost session was restored automatically.",
        );
        es.insert(
            Tr::GamingRecovered,
            "La sesión anterior de Modo Juego se restauró automáticamente.",
        );

        // Servicios
        en.insert(Tr::NavServices, "Services");
        es.insert(Tr::NavServices, "Servicios");
        en.insert(Tr::ServicesTitle, "Windows Services");
        es.insert(Tr::ServicesTitle, "Servicios de Windows");
        en.insert(
            Tr::ServicesSubtitle,
            "Enable or disable Windows services with risk labels and a Gamer preset.",
        );
        es.insert(
            Tr::ServicesSubtitle,
            "Habilita o deshabilita servicios de Windows con etiquetas de riesgo y un preset Gamer.",
        );
        en.insert(Tr::ServicesAdminRequired, "Administrator required");
        es.insert(Tr::ServicesAdminRequired, "Requiere administrador");
        en.insert(Tr::ServicesFilter, "Filter:");
        es.insert(Tr::ServicesFilter, "Filtrar:");
        en.insert(Tr::ServicesApplyGamer, "Apply Gamer preset");
        es.insert(Tr::ServicesApplyGamer, "Aplicar preset Gamer");
        en.insert(Tr::ServicesGamerPresetApplied, "Gamer preset applied:");
        es.insert(Tr::ServicesGamerPresetApplied, "Preset Gamer aplicado:");
        en.insert(Tr::ServicesAlready, "already:");
        es.insert(Tr::ServicesAlready, "ya estaban:");
        en.insert(Tr::ServicesFailed, "Failed");
        es.insert(Tr::ServicesFailed, "Falló");
        en.insert(Tr::ServicesRevertAll, "Revert all");
        es.insert(Tr::ServicesRevertAll, "Revertir todo");
        en.insert(Tr::ServicesReverted, "services restored:");
        es.insert(Tr::ServicesReverted, "servicios restaurados:");
        en.insert(Tr::ServicesSkipped, "skipped:");
        es.insert(Tr::ServicesSkipped, "omitidos:");
        en.insert(
            Tr::ServicesRevertDesc,
            "Restores all original service start types changed by Pulse.",
        );
        es.insert(
            Tr::ServicesRevertDesc,
            "Restaura todos los tipos de inicio originales cambiados por Pulse.",
        );
        en.insert(Tr::ServicesNoResults, "No services found.");
        es.insert(Tr::ServicesNoResults, "No se encontraron servicios.");

        // Settings
        en.insert(Tr::MonitorSection, "Real-time Monitor");
        es.insert(Tr::MonitorSection, "Monitor en tiempo real");
        en.insert(
            Tr::MonitorDesc,
            "How often the Dashboard, Processes, and charts refresh.",
        );
        es.insert(Tr::MonitorDesc, "Frecuencia con la que se actualizan las estadísticas de Resumen, Procesos y las gráficas.");
        en.insert(Tr::RefreshEvery, "Every");
        es.insert(Tr::RefreshEvery, "Cada");
        en.insert(Tr::VersionLabel, "Version 1.0.0");
        es.insert(Tr::VersionLabel, "Versión 1.0.0");

        en.insert(Tr::EditionLabel, "Windows 10 Optimizer · edition 1.0.0");
        es.insert(
            Tr::EditionLabel,
            "Optimizador para Windows 10 · edición 1.0.0",
        );

        en.insert(Tr::LibsLabel, "sysinfo · egui/eframe · winreg");
        es.insert(Tr::LibsLabel, "sysinfo · egui/eframe · winreg");
        en.insert(Tr::LangLabel, "Language");
        es.insert(Tr::LangLabel, "Idioma");
        en.insert(
            Tr::LangDesc,
            "Choose the interface language. The change applies instantly.",
        );
        es.insert(
            Tr::LangDesc,
            "Elige el idioma de la interfaz. El cambio se aplica al instante.",
        );
        en.insert(Tr::ProcessCol, "Process");
        es.insert(Tr::ProcessCol, "Proceso");

        // Common
        en.insert(Tr::Ok, "OK");
        es.insert(Tr::Ok, "OK");
        en.insert(Tr::Cancel, "Cancel");
        es.insert(Tr::Cancel, "Cancelar");
        en.insert(Tr::Close, "Close");
        es.insert(Tr::Close, "Cerrar");
        en.insert(Tr::Yes, "Yes");
        es.insert(Tr::Yes, "Sí");
        en.insert(Tr::No, "No");
        es.insert(Tr::No, "No");
        en.insert(Tr::Save, "Save");
        es.insert(Tr::Save, "Guardar");
        en.insert(Tr::Apply, "Apply");
        es.insert(Tr::Apply, "Aplicar");
        en.insert(Tr::Reset, "Reset");
        es.insert(Tr::Reset, "Restablecer");
        en.insert(Tr::Loading, "Loading…");
        es.insert(Tr::Loading, "Cargando…");
        en.insert(Tr::Error, "Error");
        es.insert(Tr::Error, "Error");
        en.insert(Tr::Success, "Success");
        es.insert(Tr::Success, "Éxito");
        en.insert(Tr::Warning, "Warning");
        es.insert(Tr::Warning, "Advertencia");
        en.insert(Tr::Info, "Info");
        es.insert(Tr::Info, "Info");
        en.insert(Tr::None, "None");
        es.insert(Tr::None, "Ninguno");
        en.insert(Tr::Unknown, "Unknown");
        es.insert(Tr::Unknown, "Desconocido");
        en.insert(Tr::Bytes, "B");
        es.insert(Tr::Bytes, "B");
        en.insert(Tr::KB, "KB");
        es.insert(Tr::KB, "KB");
        en.insert(Tr::MB, "MB");
        es.insert(Tr::MB, "MB");
        en.insert(Tr::GB, "GB");
        es.insert(Tr::GB, "GB");
        en.insert(Tr::TB, "TB");
        es.insert(Tr::TB, "TB");
        en.insert(Tr::Percent, "%");
        es.insert(Tr::Percent, "%");
        en.insert(Tr::Ms, "ms");
        es.insert(Tr::Ms, "ms");
        en.insert(Tr::Sec, "s");
        es.insert(Tr::Sec, "s");
        en.insert(Tr::Min, "min");
        es.insert(Tr::Min, "min");
        en.insert(Tr::Hours, "h");
        es.insert(Tr::Hours, "h");
        en.insert(Tr::Days, "d");
        es.insert(Tr::Days, "d");
        en.insert(Tr::More, "more");
        es.insert(Tr::More, "más");

        // Format / Utility
        en.insert(Tr::LessThanMin, "less than 1 min");
        es.insert(Tr::LessThanMin, "menos de 1 min");
        en.insert(Tr::UptimeDay, "d");
        es.insert(Tr::UptimeDay, "d");
        en.insert(Tr::UptimeHour, "h");
        es.insert(Tr::UptimeHour, "h");
        en.insert(Tr::UptimeMin, "min");
        es.insert(Tr::UptimeMin, "min");
        en.insert(Tr::UptimeSec, "s");
        es.insert(Tr::UptimeSec, "s");

        // NetOps / Network
        en.insert(
            Tr::AdminRequiredDns,
            "Changing DNS requires administrator privileges.",
        );
        es.insert(
            Tr::AdminRequiredDns,
            "Cambiar el DNS requiere permisos de administrador.",
        );
        en.insert(Tr::DnsFlushFailed, "Windows could not flush DNS cache.");
        es.insert(Tr::DnsFlushFailed, "Windows no pudo vaciar la caché DNS.");
        en.insert(Tr::DnsApplyFailed, "Could not apply DNS: {}");
        es.insert(Tr::DnsApplyFailed, "No se pudo aplicar el DNS: {}");
        en.insert(
            Tr::AdapterNotFound,
            "No physical adapters found. Connect a cable or Wi-Fi and press Refresh.",
        );
        es.insert(Tr::AdapterNotFound, "No se encontraron adaptadores físicos activos. Conecta un cable o Wi-Fi y pulsa Actualizar.");

        // Win / System
        en.insert(
            Tr::RecycleBinQueryFailed,
            "Could not query Recycle Bin (code 0x{:08X})",
        );
        es.insert(
            Tr::RecycleBinQueryFailed,
            "No se pudo consultar la papelera (código 0x{:08X})",
        );
        en.insert(
            Tr::RecycleBinEmptyFailed,
            "Could not empty Recycle Bin (code 0x{:08X})",
        );
        es.insert(
            Tr::RecycleBinEmptyFailed,
            "No se pudo vaciar la papelera (código 0x{:08X})",
        );
        en.insert(Tr::ProcessTrimFailed, "Could not execute {}: {}");
        es.insert(Tr::ProcessTrimFailed, "No se pudo ejecutar {}: {}");
        en.insert(
            Tr::AdminRelaunchFailed,
            "Could not relaunch as administrator.",
        );
        es.insert(
            Tr::AdminRelaunchFailed,
            "No se pudo relanzar como administrador.",
        );
        en.insert(Tr::DarkTitlebarFailed, "Could not set dark titlebar.");
        es.insert(
            Tr::DarkTitlebarFailed,
            "No se pudo forzar la barra de título oscura.",
        );
        en.insert(Tr::HiddenExecFailed, "Could not execute {}: {}");
        es.insert(Tr::HiddenExecFailed, "No se pudo ejecutar {}: {}");

        // Settings page
        en.insert(Tr::MonitorTitle, "Real-time Monitor");
        es.insert(Tr::MonitorTitle, "Monitor en tiempo real");
        en.insert(
            Tr::MonitorSubtitle,
            "How often the Dashboard, Processes, and charts refresh.",
        );
        es.insert(Tr::MonitorSubtitle, "Frecuencia con la que se actualizan las estadísticas de Resumen, Procesos y las gráficas.");
        en.insert(
            Tr::RefreshIntervalShort,
            "A shorter interval gives smoother charts; a longer one uses less CPU.",
        );
        es.insert(
            Tr::RefreshIntervalShort,
            "Un intervalo menor da gráficas más fluidas; uno mayor consume menos CPU.",
        );
        en.insert(Tr::RefreshIntervalLong, "Every {} s");
        es.insert(Tr::RefreshIntervalLong, "Cada {} s");
        en.insert(Tr::DataBackupsTitle, "Data & Backups");
        es.insert(Tr::DataBackupsTitle, "Datos y copias de seguridad");
        en.insert(Tr::DataFolder, "Data folder");
        es.insert(Tr::DataFolder, "Carpeta de datos");
        en.insert(Tr::OpenDataFolder, "Open data folder");
        es.insert(Tr::OpenDataFolder, "Abrir carpeta de datos");
        en.insert(
            Tr::BackupsCount,
            "{} original values saved in backups.json · {} of {} active tweaks",
        );
        es.insert(
            Tr::BackupsCount,
            "{} valores originales guardados en backups.json · {} de {} optimizaciones activas",
        );
        en.insert(Tr::BackupsDesc, "Before modifying any Registry value, its original content is saved so it can be restored.");
        es.insert(Tr::BackupsDesc, "Antes de modificar cualquier valor del Registro se guarda su contenido original para poder restaurarlo.");
        en.insert(Tr::RestoreBackups, "Restore all backups");
        es.insert(Tr::RestoreBackups, "Restaurar todas las copias");
        en.insert(Tr::RestoreBackupsConfirm, "{} original values stored in backups.json will be restored. This action reverts all Registry tweaks applied with Pulse. Values that no longer exist will be skipped.");
        es.insert(Tr::RestoreBackupsConfirm, "Se restaurarán los {} valores originales guardados en backups.json. Esta acción deshace todas las optimizaciones del Registro aplicadas con Pulse. Los valores que ya no existan se omitirán.");
        en.insert(Tr::AdminSectionTitle, "Administrator Permissions");
        es.insert(Tr::AdminSectionTitle, "Permisos de administrador");
        en.insert(Tr::AdminSectionDesc, "Pulse is running in limited mode. System-wide tweaks (telemetry, HAGS, TCP, power plan, DNS, system startup apps) require administrator privileges. Restarting as administrator will open a new Pulse window.");
        es.insert(Tr::AdminSectionDesc, "Pulse está en modo limitado. Las optimizaciones que afectan a todo el equipo (telemetría, HAGS, TCP, plan de energía, DNS, programas de inicio del sistema) necesitan permisos de administrador. Al reiniciar como administrador se abrirá una nueva ventana de Pulse.");
        en.insert(Tr::RelaunchAdminBtn, "Restart as Administrator");
        es.insert(Tr::RelaunchAdminBtn, "Reiniciar como administrador");

        // Settings page (main title & appearance)
        en.insert(Tr::SettingsTitle, "Settings");
        es.insert(Tr::SettingsTitle, "Ajustes");
        en.insert(
            Tr::SettingsSubtitle,
            "Customize Pulse Optimizer and manage your backups.",
        );
        es.insert(
            Tr::SettingsSubtitle,
            "Personaliza Pulse Optimizer y gestiona tus copias de seguridad.",
        );
        en.insert(Tr::AppearanceTitle, "Appearance");
        es.insert(Tr::AppearanceTitle, "Apariencia");
        en.insert(
            Tr::AppearanceDesc,
            "Choose the interface accent color. The change applies and saves instantly.",
        );
        es.insert(
            Tr::AppearanceDesc,
            "Elige el color de acento de la interfaz. El cambio se aplica y se guarda al instante.",
        );
        en.insert(Tr::AppearanceStyleTitle, "Appearance style");
        es.insert(Tr::AppearanceStyleTitle, "Estilo de apariencia");
        en.insert(
            Tr::AppearanceStyleDesc,
            "Choose the UI surface style. Dark uses charcoal surfaces; AMOLED uses pure black (#000000) to turn off pixels on OLED screens.",
        );
        es.insert(
            Tr::AppearanceStyleDesc,
            "Elige el estilo de superficie de la interfaz. Dark usa superficies carbón; AMOLED usa negro puro (#000000) para apagar píxeles en pantallas OLED.",
        );
        en.insert(Tr::AppearanceDark, "Dark");
        es.insert(Tr::AppearanceDark, "Oscuro");
        en.insert(Tr::AppearanceAmoled, "AMOLED");
        es.insert(Tr::AppearanceAmoled, "AMOLED");

        // Power
        en.insert(Tr::PowerPlanUltimate, "Ultimate Performance");
        es.insert(Tr::PowerPlanUltimate, "Rendimiento Máximo");
        en.insert(
            Tr::PowerPlanCreateFailed,
            "Windows does not allow creating this power plan in your edition ({})",
        );
        es.insert(
            Tr::PowerPlanCreateFailed,
            "Windows no permite crear este plan de energía en tu edición ({})",
        );
        en.insert(
            Tr::PowerPlanDuplicateFailed,
            "Could not identify the new power plan.",
        );
        es.insert(
            Tr::PowerPlanDuplicateFailed,
            "No se pudo identificar el nuevo plan de energía.",
        );

        // Theme
        en.insert(Tr::ColorAmber, "Amber");
        es.insert(Tr::ColorAmber, "Ámbar");
        en.insert(Tr::ColorCyan, "Cyan");
        es.insert(Tr::ColorCyan, "Cian");
        en.insert(Tr::ColorViolet, "Violet");
        es.insert(Tr::ColorViolet, "Violeta");
        en.insert(Tr::ColorEmerald, "Emerald");
        es.insert(Tr::ColorEmerald, "Esmeralda");

        // Tweaks
        en.insert(Tr::TweakRevertFailed, "Could not revert \"{}\": {}");
        es.insert(Tr::TweakRevertFailed, "No se pudo revertir \"{}\": {}");
        en.insert(Tr::TweakRevertPartial, "Could not revert all of \"{}\": {}");
        es.insert(
            Tr::TweakRevertPartial,
            "No se pudo revertir todo de \"{}\": {}",
        );

        Self { en, es }
    }

    fn get(&self, lang: Language, key: Tr) -> &'static str {
        match lang {
            Language::En => self.en.get(&key).copied().unwrap_or(""),
            Language::Es => self.es.get(&key).copied().unwrap_or(""),
        }
    }
}

/// Global translator instance.
static TRANSLATOR: once_cell::sync::Lazy<Translator> = once_cell::sync::Lazy::new(Translator::new);

/// Get translation for current language.
pub fn tr(key: Tr) -> &'static str {
    TRANSLATOR.get(current_language(), key)
}

/// Get translation with a single format argument.
pub fn tr_fmt(key: Tr, arg: &str) -> String {
    let base = tr(key);
    base.replace("{}", arg)
}

/// Get translation with two format arguments.
pub fn tr_fmt2(key: Tr, arg1: &str, arg2: &str) -> String {
    let base = tr(key);
    base.replacen("{}", arg1, 1).replacen("{}", arg2, 1)
}

/// Get translation with three format arguments.
pub fn tr_fmt3(key: Tr, arg1: &str, arg2: &str, arg3: &str) -> String {
    let base = tr(key);
    base.replacen("{}", arg1, 1)
        .replacen("{}", arg2, 1)
        .replacen("{}", arg3, 1)
}

thread_local! {
    static CURRENT_LANG: std::cell::RefCell<Language> = std::cell::RefCell::new(Language::En);
}

pub fn current_language() -> Language {
    CURRENT_LANG.with(|l| *l.borrow())
}

pub fn set_language(lang: Language) {
    CURRENT_LANG.with(|l| *l.borrow_mut() = lang);
}

pub fn init_language(lang: Language) {
    set_language(lang);
}
