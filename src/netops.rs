//! Utilidades de red: adaptadores, DNS y prueba de latencia.

use serde::Deserialize;

use crate::i18n::tr;
use crate::win;

#[derive(Clone, Debug)]
pub struct AdapterInfo {
    pub name: String,
    pub desc: String,
    pub if_index: u32,
    pub dns4: String,
    pub dns6: String,
    pub ipv4: String,
}

#[derive(Deserialize)]
struct RawAdapter {
    #[serde(rename = "Name", default)]
    name: Option<String>,
    #[serde(rename = "InterfaceDescription", default)]
    desc: Option<String>,
    #[serde(rename = "ifIndex", default)]
    if_index: Option<u32>,
    #[serde(rename = "Dns4", default)]
    dns4: Option<String>,
    #[serde(rename = "Dns6", default)]
    dns6: Option<String>,
    #[serde(rename = "Ipv4", default)]
    ipv4: Option<String>,
}

/// Presets de DNS: (nombre, descripción, servidores IPv4).
pub const DNS_PRESETS: [(&str, &str, &[&str]); 4] = [
    ("Cloudflare", "1.1.1.1 · 1.0.0.1", &["1.1.1.1", "1.0.0.1"]),
    ("Google", "8.8.8.8 · 8.8.4.4", &["8.8.8.8", "8.8.4.4"]),
    (
        "Quad9",
        "9.9.9.9 · 149.112.112.112",
        &["9.9.9.9", "149.112.112.112"],
    ),
    (
        "OpenDNS",
        "208.67.222.222 · 208.67.220.220",
        &["208.67.222.222", "208.67.220.220"],
    ),
];

/// Lista los adaptadores físicos activos con su DNS e IP actuales.
pub fn list_adapters() -> Result<Vec<AdapterInfo>, String> {
    let script = r#"
$out = @(Get-NetAdapter -Physical -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' } | ForEach-Object {
  $ifIndex = [int]$_.ifIndex
  $dns4 = @((Get-DnsClientServerAddress -InterfaceIndex $ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue).ServerAddresses) -join ', '
  $dns6 = @((Get-DnsClientServerAddress -InterfaceIndex $ifIndex -AddressFamily IPv6 -ErrorAction SilentlyContinue).ServerAddresses) -join ', '
  $ip = (Get-NetIPAddress -InterfaceIndex $ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue | Where-Object { $_.IPAddress -notlike '169.254.*' } | Select-Object -First 1).IPAddress
  [pscustomobject]@{
    Name = [string]$_.Name
    InterfaceDescription = [string]$_.InterfaceDescription
    ifIndex = $ifIndex
    Dns4 = $dns4
    Dns6 = $dns6
    Ipv4 = [string]$ip
  }
})
if ($out.Count -eq 0) { '[]' } else { ConvertTo-Json -InputObject $out -Compress -Depth 3 }
"#;
    let stdout = win::run_powershell(script)?;
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let value: serde_json::Value = serde_json::from_str(trimmed)
        .map_err(|e| format!("Respuesta inesperada de Windows: {e}"))?;
    let list: Vec<serde_json::Value> = match value {
        serde_json::Value::Array(items) => items,
        other => vec![other],
    };
    let mut adapters = Vec::new();
    for item in list {
        let Ok(raw) = serde_json::from_value::<RawAdapter>(item) else {
            continue;
        };
        let Some(if_index) = raw.if_index else {
            continue;
        };
        adapters.push(AdapterInfo {
            name: raw.name.unwrap_or_else(|| "Adapter".to_string()),
            desc: raw.desc.unwrap_or_default(),
            if_index,
            dns4: raw.dns4.unwrap_or_default().trim().to_string(),
            dns6: raw.dns6.unwrap_or_default().trim().to_string(),
            ipv4: raw.ipv4.unwrap_or_default().trim().to_string(),
        });
    }
    Ok(adapters)
}

/// Aplica servidores DNS estáticos IPv4 a un adaptador. `None` restaura el DNS automático (DHCP).
pub fn apply_dns(if_index: u32, servers: Option<&[&str]>) -> Result<(), String> {
    if !win::is_admin() {
        return Err(tr(crate::i18n::Tr::AdminRequiredDns).to_string());
    }
    let script = match servers {
        Some(list) if !list.is_empty() => {
            let addrs: Vec<String> = list.iter().map(|s| format!("'{s}'")).collect();
            format!(
                "Set-DnsClientServerAddress -InterfaceIndex {if_index} -ServerAddresses @({}) -ErrorAction Stop | Out-Null",
                addrs.join(",")
            )
        }
        _ => format!(
            "Set-DnsClientServerAddress -InterfaceIndex {if_index} -ResetServerAddresses -ErrorAction Stop | Out-Null"
        ),
    };
    win::run_powershell(&script).map(|_| ()).map_err(|e| {
        tr(crate::i18n::Tr::DnsApplyFailed)
            .replace("{}", &e)
            .to_string()
    })
}

/// Vacía la caché de resolución DNS.
pub fn flush_dns() -> Result<(), String> {
    let out = win::run_hidden("ipconfig", &["/flushdns"])?;
    if out.status.success() {
        Ok(())
    } else {
        Err(tr(crate::i18n::Tr::DnsFlushFailed).to_string())
    }
}

#[derive(Clone, Debug)]
pub struct BenchResult {
    pub label: &'static str,
    pub server: &'static str,
    pub ms: Option<f64>,
}

/// Mide la latencia media de resolución DNS de cada preset (2 consultas por servidor).
/// Valida que nslookup realmente devuelva una IP antes de contar el tiempo.
pub fn bench_dns() -> Vec<BenchResult> {
    let mut servers: Vec<&str> = Vec::new();
    for (_, _, list) in DNS_PRESETS {
        servers.push(list[0]);
    }
    let server_list = servers
        .iter()
        .map(|s| format!("'{s}'"))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        r#"
$results = @()
foreach ($s in @({server_list})) {{
  $times = @()
  foreach ($i in 1..2) {{
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $result = nslookup www.microsoft.com $s 2>&1
    $sw.Stop()
    $ok = $false
    if ($LASTEXITCODE -eq 0 -and $result -match 'Address:.*\d+\.\d+\.\d+\.\d+') {{
      $ok = $true
    }}
    if ($ok) {{
      $times += $sw.Elapsed.TotalMilliseconds
    }}
  }}
  $ms = $null
  if ($times.Count -gt 0) {{
    $ms = [math]::Round((($times | Measure-Object -Average).Average), 1)
  }}
  $results += [pscustomobject]@{{ server = $s; ms = $ms }}
}}
ConvertTo-Json -InputObject $results -Compress
"#
    );
    let mut out: Vec<BenchResult> = DNS_PRESETS
        .iter()
        .map(|(label, _, list)| BenchResult {
            label,
            server: list[0],
            ms: None,
        })
        .collect();
    let Ok(stdout) = win::run_powershell(&script) else {
        return out;
    };
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return out;
    }
    let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return out;
    };
    let items: Vec<serde_json::Value> = match value {
        serde_json::Value::Array(v) => v,
        other => vec![other],
    };
    for item in items {
        let Some(server) = item.get("server").and_then(|v| v.as_str()) else {
            continue;
        };
        let ms = item.get("ms").and_then(|v| v.as_f64());
        if let Some(entry) = out
            .iter_mut()
            .find(|r| r.server.eq_ignore_ascii_case(server))
        {
            entry.ms = ms;
        }
    }
    out
}

/// Mide la latencia ICMP (ping) real hacia cada servidor DNS usando ping.exe.
/// Devuelve ms por servidor o None si no responde.
pub fn bench_ping() -> Vec<BenchResult> {
    let mut out: Vec<BenchResult> = DNS_PRESETS
        .iter()
        .map(|(label, _, list)| BenchResult {
            label,
            server: list[0],
            ms: None,
        })
        .collect();
    for entry in out.iter_mut() {
        let Ok(output) = std::process::Command::new("ping")
            .args(["-n", "2", "-w", "2000", entry.server])
            .output()
        else {
            continue;
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        // Buscar líneas tipo "Respuesta desde X.X.X.X: bytes=32 tiempo=XXms TTL=XX"
        let mut times: Vec<f64> = Vec::new();
        for line in stdout.lines() {
            if let Some(t) = line.split("tiempo=").nth(1).and_then(|s| s.split("ms").next()) {
                if let Ok(ms) = t.trim().parse::<f64>() {
                    times.push(ms);
                }
            }
        }
        if !times.is_empty() {
            let avg: f64 = times.iter().sum::<f64>() / times.len() as f64;
            entry.ms = Some((avg * 10.0).round() / 10.0);
        }
    }
    out
}
