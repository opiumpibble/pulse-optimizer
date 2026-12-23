//! Monitor del sistema en tiempo real basado en `sysinfo`.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use sysinfo::{Disks, Gpus, Networks, Pid, ProcessesToUpdate, System};

pub const HISTORY_LEN: usize = 75;

#[derive(Clone, Copy, Default)]
pub struct Sample {
    pub cpu: f32,
    pub ram: f32,
    pub gpu: f32,
}

#[derive(Clone, Debug)]
pub struct DriveInfo {
    pub mount: String,
    pub name: String,
    pub total: u64,
    pub free: u64,
    pub fs: String,
    pub removable: bool,
}

#[derive(Clone, Debug)]
pub struct GpuInfo {
    pub name: String,
    pub usage: Option<f32>,
    pub used_mem: Option<u64>,
    pub total_mem: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub mem: u64,
    pub exe: String,
}

pub struct Monitor {
    sys: System,
    networks: Option<Networks>,
    disks: Option<Disks>,
    gpus: Option<Gpus>,
    last_tick: Instant,
    ticks: u64,

    pub samples: VecDeque<Sample>,
    pub cpu_usage: f32,
    pub per_core: Vec<f32>,
    pub ram_used: u64,
    pub ram_total: u64,
    pub ram_available: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub gpu: Option<GpuInfo>,
    pub drives: Vec<DriveInfo>,
    pub net_down: f32, // bytes/s
    pub net_up: f32,   // bytes/s
    pub net_down_total: u64,
    pub net_up_total: u64,
    pub cpu_brand: String,
    pub cores_logical: usize,
    pub cores_physical: usize,
    pub cpu_freq_mhz: u64,
    pub host_name: String,
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub uptime: u64,
    pub processes: Vec<ProcInfo>,
}

impl Monitor {
    pub fn new() -> Self {
        let sys = System::new_all().expect("sysinfo failed to initialize");
        // Warm up CPU metrics: need two readings with a delay for accurate CPU usage
        // This brief delay (~1s on Windows) ensures accurate CPU % from the first frame
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        let mut sys = sys;
        sys.refresh_cpu_usage();
        sys.refresh_memory();

        let networks = Networks::new_with_refreshed_list().ok();
        let disks = Disks::new_with_refreshed_list().ok();
        let gpus = Gpus::new_with_refreshed_list().ok();

        let mut mon = Self {
            sys,
            networks,
            disks,
            gpus,
            last_tick: Instant::now(),
            ticks: 0,
            samples: VecDeque::with_capacity(HISTORY_LEN),
            cpu_usage: 0.0,
            per_core: Vec::new(),
            ram_used: 0,
            ram_total: 0,
            ram_available: 0,
            swap_used: 0,
            swap_total: 0,
            gpu: None,
            drives: Vec::new(),
            net_down: 0.0,
            net_up: 0.0,
            net_down_total: 0,
            net_up_total: 0,
            cpu_brand: "CPU".to_string(),
            cores_logical: 0,
            cores_physical: 0,
            cpu_freq_mhz: 0,
            host_name: "—".to_string(),
            os_name: "Windows".to_string(),
            os_version: String::new(),
            kernel_version: String::new(),
            uptime: 0,
            processes: Vec::new(),
        };
        mon.gather_meta();
        mon.apply_snapshot(0.0, false);
        mon.last_tick = Instant::now();
        mon
    }

    fn gather_meta(&mut self) {
        let brand = self
            .sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "CPU desconocida".to_string());
        self.cpu_brand = brand;
        self.cores_logical = self.sys.cpus().len();
        self.cores_physical = System::physical_core_count().unwrap_or(self.cores_logical);
        self.cpu_freq_mhz = self
            .sys
            .cpus()
            .iter()
            .map(|c| c.frequency())
            .max()
            .unwrap_or(0);
        self.host_name = System::host_name().unwrap_or_else(|_| "Este equipo".to_string());
        self.os_name = System::long_os_version()
            .or_else(|_| System::name())
            .unwrap_or_else(|_| "Windows".to_string());
        self.os_version = System::os_version().unwrap_or_default();
        self.kernel_version = System::kernel_version().unwrap_or_default();
    }

    /// Refresca si ya pasó el intervalo indicado. Devuelve true si hubo refresco.
    pub fn tick(&mut self, interval: Duration) -> bool {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick);
        if elapsed >= interval {
            self.last_tick = now;
            self.refresh(elapsed.as_secs_f32().clamp(0.2, 10.0));
            true
        } else {
            false
        }
    }

    pub fn refresh(&mut self, dt: f32) {
        self.ticks += 1;
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        if let Some(networks) = &mut self.networks {
            networks.refresh(true);
        }
        if let Some(disks) = &mut self.disks {
            disks.refresh(true);
        }
        if let Some(gpus) = &mut self.gpus {
            gpus.refresh(true);
        }
        self.sys.refresh_processes(ProcessesToUpdate::All, true);
        self.apply_snapshot(dt, true);
    }

    fn apply_snapshot(&mut self, dt: f32, push_history: bool) {
        // CPU
        self.cpu_usage = self.sys.global_cpu_usage().clamp(0.0, 100.0);
        self.per_core = self
            .sys
            .cpus()
            .iter()
            .map(|c| c.usage().clamp(0.0, 100.0))
            .collect();
        let freq = self
            .sys
            .cpus()
            .iter()
            .map(|c| c.frequency())
            .max()
            .unwrap_or(0);
        if freq > 0 {
            self.cpu_freq_mhz = freq;
        }

        // Memoria
        self.ram_total = self.sys.total_memory();
        self.ram_used = self.sys.used_memory();
        self.ram_available = self.sys.available_memory();
        self.swap_total = self.sys.total_swap();
        self.swap_used = self.sys.used_swap();

        // GPU principal
        self.gpu = None;
        if let Some(gpus) = &self.gpus {
            for gpu in gpus {
                let model = gpu.model().unwrap_or("").trim().to_string();
                let vendor = gpu.vendor().unwrap_or("").trim().to_string();
                let name = if model.is_empty() {
                    if vendor.is_empty() {
                        "GPU".to_string()
                    } else {
                        vendor
                    }
                } else if !vendor.is_empty()
                    && !model.to_lowercase().contains(&vendor.to_lowercase())
                    && vendor.len() > 3
                {
                    format!("{model}")
                } else {
                    model
                };
                self.gpu = Some(GpuInfo {
                    name,
                    usage: gpu.usage().map(|u| u.clamp(0.0, 100.0)),
                    used_mem: gpu.used_memory(),
                    total_mem: gpu.total_memory(),
                });
                break;
            }
        }

        // Discos
        let mut drives: Vec<DriveInfo> = Vec::new();
        if let Some(disks) = &self.disks {
            for d in disks {
                let total = d.total_space();
                if total == 0 {
                    continue;
                }
                let mount = d.mount_point().to_string_lossy().to_string();
                let name = d.name().to_string_lossy().to_string();
                let fs = d.file_system().to_string_lossy().to_string();
                drives.push(DriveInfo {
                    mount,
                    name,
                    total,
                    free: d.available_space(),
                    fs,
                    removable: d.is_removable(),
                });
            }
        }
        drives.sort_by(|a, b| a.mount.cmp(&b.mount));
        self.drives = drives;

        // Red (delta desde el último refresh)
        let mut down = 0u64;
        let mut up = 0u64;
        let mut down_total = 0u64;
        let mut up_total = 0u64;
        if let Some(networks) = &self.networks {
            for (_name, data) in networks {
                down = down.saturating_add(data.received());
                up = up.saturating_add(data.transmitted());
                down_total = down_total.saturating_add(data.total_received());
                up_total = up_total.saturating_add(data.total_transmitted());
            }
        }
        self.net_down = if dt > 0.0 { down as f32 / dt } else { 0.0 };
        self.net_up = if dt > 0.0 { up as f32 / dt } else { 0.0 };
        self.net_down_total = down_total;
        self.net_up_total = up_total;

        // Procesos
        let mut procs: Vec<ProcInfo> = Vec::with_capacity(self.sys.processes().len());
        for (pid, p) in self.sys.processes() {
            procs.push(ProcInfo {
                pid: pid.as_u32(),
                name: p.name().to_string_lossy().to_string(),
                cpu: p.cpu_usage().max(0.0),
                mem: p.memory(),
                exe: p
                    .exe()
                    .map(|e| e.to_string_lossy().to_string())
                    .unwrap_or_default(),
            });
        }
        procs.sort_by(|a, b| {
            b.cpu
                .partial_cmp(&a.cpu)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.mem.cmp(&a.mem))
        });
        self.processes = procs;

        self.uptime = System::uptime().unwrap_or(0);

        let ram_pct = if self.ram_total > 0 {
            self.ram_used as f32 / self.ram_total as f32 * 100.0
        } else {
            0.0
        };
        let gpu_pct = self.gpu.as_ref().and_then(|g| g.usage).unwrap_or(0.0);
        if push_history {
            if self.samples.len() >= HISTORY_LEN {
                self.samples.pop_front();
            }
            self.samples.push_back(Sample {
                cpu: self.cpu_usage,
                ram: ram_pct,
                gpu: gpu_pct,
            });
        } else {
            // Semilla inicial para que las gráficas no empiecen vacías.
            self.samples.clear();
            for _ in 0..HISTORY_LEN {
                self.samples.push_back(Sample {
                    cpu: self.cpu_usage,
                    ram: ram_pct,
                    gpu: gpu_pct,
                });
            }
        }
    }

    pub fn ram_percent(&self) -> f32 {
        if self.ram_total > 0 {
            self.ram_used as f32 / self.ram_total as f32 * 100.0
        } else {
            0.0
        }
    }

    pub fn system_drive(&self) -> Option<&DriveInfo> {
        self.drives
            .iter()
            .find(|d| d.mount.eq_ignore_ascii_case("C:\\"))
            .or_else(|| self.drives.first())
    }

    /// Finaliza un proceso por PID. Devuelve true si el sistema lo terminó.
    pub fn kill_process(&mut self, pid: u32) -> bool {
        let ok = self
            .sys
            .process(Pid::from_u32(pid))
            .map(|p| p.kill())
            .unwrap_or(false);
        if ok {
            self.sys.refresh_processes(ProcessesToUpdate::All, true);
        }
        ok
    }

    /// Refresca solo la memoria (para medir el efecto de liberar RAM).
    pub fn refresh_memory_only(&mut self) {
        self.sys.refresh_memory();
        self.ram_total = self.sys.total_memory();
        self.ram_used = self.sys.used_memory();
        self.ram_available = self.sys.available_memory();
    }

    pub fn cpu_series(&self, f: impl Fn(&Sample) -> f32) -> Vec<f32> {
        self.samples.iter().map(f).collect()
    }
}
