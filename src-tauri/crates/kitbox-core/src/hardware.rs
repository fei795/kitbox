use crate::models::{
    CpuInfo, DiskInfo, GpuInfo, HardwareSnapshot, MemoryInfo, MemoryModule, MonitorInfo,
    MotherboardInfo, NetworkInfo, OsInfo,
};
use anyhow::Result;

/// Collects a static one-shot hardware specification sheet (no background polling, no drivers).
pub fn collect_hardware_snapshot() -> Result<HardwareSnapshot> {
    #[cfg(target_os = "windows")]
    {
        collect_windows_hardware()
    }
    #[cfg(target_os = "linux")]
    {
        collect_linux_hardware()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        Ok(fallback_snapshot())
    }
}

pub fn format_hardware_text(snap: &HardwareSnapshot) -> String {
    let mut lines = vec![
        format!("=== 硬件配置清单 ({}) ===", snap.hostname),
        format!("采集时间: {}", snap.collected_at),
        format!(
            "操作系统: {} {} ({}, {})",
            snap.os.name, snap.os.version, snap.os.build, snap.os.arch
        ),
        format!(
            "处理器  : {} ({} 核 {} 线程, {})",
            snap.cpu.name, snap.cpu.cores, snap.cpu.threads, snap.cpu.base_clock
        ),
        format!(
            "主板    : {} {} (BIOS {})",
            snap.motherboard.manufacturer, snap.motherboard.product, snap.motherboard.bios_version
        ),
    ];

    if snap.memory.modules.is_empty() {
        lines.push(format!("内存    : {:.1} GB", snap.memory.total_gb));
    } else {
        let detail: Vec<String> = snap
            .memory
            .modules
            .iter()
            .map(|m| {
                let speed = m
                    .speed_mhz
                    .map(|s| format!(" {s}MHz"))
                    .unwrap_or_default();
                format!(
                    "{} {:.0}GB{}",
                    if m.manufacturer.is_empty() {
                        "DIMM"
                    } else {
                        &m.manufacturer
                    },
                    m.capacity_gb,
                    speed
                )
            })
            .collect();
        lines.push(format!(
            "内存    : {:.1} GB ({})",
            snap.memory.total_gb,
            detail.join(" + ")
        ));
    }

    for (i, g) in snap.gpus.iter().enumerate() {
        let label = if i == 0 { "显卡    :" } else { "         " };
        lines.push(format!("{label} {} ({}, 驱动 {})", g.name, g.vram, g.driver_version));
    }

    for (i, d) in snap.disks.iter().enumerate() {
        let label = if i == 0 { "硬盘    :" } else { "         " };
        lines.push(format!(
            "{label} {} ({:.0} GB, {} / {})",
            d.model, d.size_gb, d.media_type, d.interface_type
        ));
    }

    for (i, m) in snap.monitors.iter().enumerate() {
        let label = if i == 0 { "显示器  :" } else { "         " };
        lines.push(format!("{label} {} ({} @ {})", m.name, m.resolution, m.refresh_rate));
    }

    lines.join("\n")
}

#[cfg(target_os = "windows")]
fn collect_windows_hardware() -> Result<HardwareSnapshot> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let ps_script = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'SilentlyContinue'
$os = Get-CimInstance Win32_OperatingSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$board = Get-CimInstance Win32_BaseBoard | Select-Object -First 1
$bios = Get-CimInstance Win32_BIOS | Select-Object -First 1
$mems = @(Get-CimInstance Win32_PhysicalMemory | ForEach-Object {
  @{
    slot = [string]$_.DeviceLocator
    manufacturer = ([string]$_.Manufacturer).Trim()
    capacity_gb = [math]::Round($_.Capacity / 1GB, 2)
    speed_mhz = if ($_.ConfiguredClockSpeed) { [int]$_.ConfiguredClockSpeed } elseif ($_.Speed) { [int]$_.Speed } else { $null }
    part_number = ([string]$_.PartNumber).Trim()
  }
})
$gpus = @(Get-CimInstance Win32_VideoController | ForEach-Object {
  $vramGb = if ($_.AdapterRAM -gt 0) { "{0:N1} GB" -f ($_.AdapterRAM / 1GB) } else { "集成/共享显存" }
  @{
    name = [string]$_.Name
    manufacturer = [string]$_.AdapterCompatibility
    vram = $vramGb
    driver_version = [string]$_.DriverVersion
  }
})
$disks = @(Get-CimInstance Win32_DiskDrive | ForEach-Object {
  @{
    model = ([string]$_.Model).Trim()
    size_gb = [math]::Round($_.Size / 1GB, 1)
    interface_type = [string]$_.InterfaceType
    media_type = [string]$_.MediaType
  }
})
$monitors = @(Get-CimInstance Win32_VideoController | Where-Object { $_.CurrentHorizontalResolution -gt 0 } | ForEach-Object {
  @{
    name = [string]$_.Name
    resolution = "$($_.CurrentHorizontalResolution) × $($_.CurrentVerticalResolution)"
    refresh_rate = "$($_.CurrentRefreshRate) Hz"
  }
})
$nets = @(Get-CimInstance Win32_NetworkAdapterConfiguration | Where-Object { $_.IPEnabled -and $_.IPAddress } | ForEach-Object {
  $ipv4 = ($_.IPAddress | Where-Object { $_ -match '^\d+\.\d+\.\d+\.\d+$' } | Select-Object -First 1)
  @{
    name = [string]$_.Description
    mac = [string]$_.MACAddress
    ipv4 = [string]$ipv4
  }
})
$uptimeSpan = (Get-Date) - $os.LastBootUpTime
$uptimeStr = "{0} 天 {1} 小时 {2} 分钟" -f $uptimeSpan.Days, $uptimeSpan.Hours, $uptimeSpan.Minutes
$totalMemGb = [math]::Round(($os.TotalVisibleMemorySize * 1KB) / 1GB, 1)
if ($mems.Count -gt 0) {
  $sumMem = ($mems | Measure-Object -Property capacity_gb -Sum).Sum
  if ($sumMem -gt 0) { $totalMemGb = [math]::Round($sumMem, 1) }
}
$obj = @{
  hostname = $env:COMPUTERNAME
  os = @{
    name = ([string]$os.Caption).Trim()
    version = [string]$os.Version
    build = "Build $($os.BuildNumber)"
    arch = [string]$os.OSArchitecture
    uptime = $uptimeStr
  }
  cpu = @{
    name = ([string]$cpu.Name).Trim()
    manufacturer = [string]$cpu.Manufacturer
    cores = [int]$cpu.NumberOfCores
    threads = [int]$cpu.NumberOfLogicalProcessors
    base_clock = if ($cpu.MaxClockSpeed) { "{0:N2} GHz" -f ($cpu.MaxClockSpeed / 1000.0) } else { "未知" }
  }
  motherboard = @{
    manufacturer = ([string]$board.Manufacturer).Trim()
    product = ([string]$board.Product).Trim()
    bios_version = ([string]$bios.SMBIOSBIOSVersion).Trim()
    bios_date = if ($bios.ReleaseDate) { $bios.ReleaseDate.ToString("yyyy-MM-dd") } else { "" }
  }
  memory = @{
    total_gb = $totalMemGb
    modules = $mems
  }
  gpus = $gpus
  disks = $disks
  monitors = $monitors
  network = $nets
}
$obj | ConvertTo-Json -Depth 6 -Compress
"#;

    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(stdout.trim())?;

    let get_str = |ptr: &str| -> String {
        parsed
            .pointer(ptr)
            .and_then(|v| v.as_str())
            .unwrap_or("未知")
            .to_string()
    };

    Ok(HardwareSnapshot {
        collected_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        hostname: get_str("/hostname"),
        platform: "windows".into(),
        os: OsInfo {
            name: get_str("/os/name"),
            version: get_str("/os/version"),
            build: get_str("/os/build"),
            arch: get_str("/os/arch"),
            uptime: get_str("/os/uptime"),
        },
        cpu: CpuInfo {
            name: get_str("/cpu/name"),
            manufacturer: get_str("/cpu/manufacturer"),
            cores: parsed.pointer("/cpu/cores").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
            threads: parsed.pointer("/cpu/threads").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
            base_clock: get_str("/cpu/base_clock"),
        },
        motherboard: MotherboardInfo {
            manufacturer: get_str("/motherboard/manufacturer"),
            product: get_str("/motherboard/product"),
            bios_version: get_str("/motherboard/bios_version"),
            bios_date: get_str("/motherboard/bios_date"),
        },
        memory: serde_json::from_value(parsed["memory"].clone()).unwrap_or(MemoryInfo {
            total_gb: 0.0,
            modules: vec![],
        }),
        gpus: serde_json::from_value(parsed["gpus"].clone()).unwrap_or_default(),
        disks: serde_json::from_value(parsed["disks"].clone()).unwrap_or_default(),
        monitors: serde_json::from_value(parsed["monitors"].clone()).unwrap_or_default(),
        network: serde_json::from_value(parsed["network"].clone()).unwrap_or_default(),
    })
}

#[cfg(target_os = "linux")]
fn collect_linux_hardware() -> Result<HardwareSnapshot> {
    use std::fs;
    use std::process::Command;

    let read_trim = |p: &str| -> String {
        fs::read_to_string(p)
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };

    let hostname = read_trim("/etc/hostname");
    let hostname = if hostname.is_empty() {
        "linux-dev".into()
    } else {
        hostname
    };

    // OS info from /etc/os-release
    let os_release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let mut os_name = "Linux".to_string();
    let mut os_version = String::new();
    for line in os_release.lines() {
        if let Some(v) = line.strip_prefix("PRETTY_NAME=") {
            os_name = v.trim_matches('"').to_string();
        } else if let Some(v) = line.strip_prefix("VERSION_ID=") {
            os_version = v.trim_matches('"').to_string();
        }
    }
    let kernel = Command::new("uname")
        .arg("-r")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into());
    let arch = std::env::consts::ARCH.to_string();

    let uptime_secs: u64 = read_trim("/proc/uptime")
        .split_whitespace()
        .next()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0) as u64;
    let days = uptime_secs / 86400;
    let hours = (uptime_secs % 86400) / 3600;
    let mins = (uptime_secs % 3600) / 60;
    let uptime = format!("{days} 天 {hours} 小时 {mins} 分钟");

    // CPU info from /proc/cpuinfo
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let mut cpu_name = "Unknown CPU".to_string();
    let mut cpu_vendor = String::new();
    let mut threads: u32 = 0;
    let mut cores: u32 = 0;
    let mut max_mhz: f64 = 0.0;
    for line in cpuinfo.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let k = k.trim();
            let v = v.trim();
            match k {
                "processor" => threads += 1,
                "model name" if cpu_name == "Unknown CPU" => cpu_name = v.to_string(),
                "vendor_id" if cpu_vendor.is_empty() => cpu_vendor = v.to_string(),
                "cpu cores" if cores == 0 => cores = v.parse().unwrap_or(0),
                "cpu MHz" => {
                    if let Ok(mhz) = v.parse::<f64>() {
                        if mhz > max_mhz {
                            max_mhz = mhz;
                        }
                    }
                }
                _ => {}
            }
        }
    }
    if cores == 0 {
        cores = threads;
    }
    let base_clock = if max_mhz > 0.0 {
        format!("{:.2} GHz", max_mhz / 1000.0)
    } else {
        "未知".into()
    };

    // Motherboard / BIOS from /sys/class/dmi/id
    let mb_vendor = read_trim("/sys/class/dmi/id/board_vendor");
    let mb_product = read_trim("/sys/class/dmi/id/board_name");
    let bios_ver = read_trim("/sys/class/dmi/id/bios_version");
    let bios_date = read_trim("/sys/class/dmi/id/bios_date");

    // Memory from /proc/meminfo
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let total_kb: f64 = meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|n| n.parse::<f64>().ok())
        .unwrap_or(0.0);
    let total_gb = (total_kb / 1024.0 / 1024.0 * 10.0).round() / 10.0;

    // GPUs via lspci
    let mut gpus = Vec::new();
    if let Ok(out) = Command::new("lspci").arg("-mm").output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if line.contains("VGA compatible controller") || line.contains("3D controller") {
                let parts: Vec<&str> = line.split('"').collect();
                if parts.len() >= 6 {
                    gpus.push(GpuInfo {
                        manufacturer: parts[3].to_string(),
                        name: parts[5].to_string(),
                        vram: "开发预览模式".into(),
                        driver_version: "Linux DRM".into(),
                    });
                }
            }
        }
    }

    // Disks via lsblk
    let mut disks = Vec::new();
    if let Ok(out) = Command::new("lsblk")
        .args(["-J", "-d", "-b", "-o", "NAME,MODEL,SIZE,TRAN,ROTA,TYPE"])
        .output()
    {
        if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&out.stdout) {
            if let Some(arr) = val.get("blockdevices").and_then(|v| v.as_array()) {
                for d in arr {
                    if d.get("type").and_then(|v| v.as_str()) != Some("disk") {
                        continue;
                    }
                    let dev_name = d.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    if dev_name.starts_with("zram") || dev_name.starts_with("loop") {
                        continue;
                    }
                    let size_b = d.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
                    if size_b == 0 {
                        continue;
                    }
                    let model = d
                        .get("model")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Unknown Disk")
                        .trim()
                        .to_string();
                    let tran = d
                        .get("tran")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Unknown")
                        .to_uppercase();
                    let rota = d.get("rota").and_then(|v| v.as_bool()).unwrap_or(false);
                    disks.push(DiskInfo {
                        model,
                        size_gb: ((size_b as f64 / 1_000_000_000.0) * 10.0).round() / 10.0,
                        interface_type: tran,
                        media_type: if rota { "HDD".into() } else { "SSD".into() },
                    });
                }
            }
        }
    }

    // Monitors via /sys/class/drm/*/modes
    let mut monitors = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for e in entries.flatten() {
            let p = e.path();
            let status = fs::read_to_string(p.join("status")).unwrap_or_default();
            if status.trim() == "connected" {
                let mode = fs::read_to_string(p.join("modes"))
                    .unwrap_or_default()
                    .lines()
                    .next()
                    .unwrap_or("未知")
                    .replace('x', " × ");
                monitors.push(MonitorInfo {
                    name: e.file_name().to_string_lossy().to_string(),
                    resolution: mode,
                    refresh_rate: "自动".into(),
                });
            }
        }
    }

    // Network interfaces via ip -j addr
    let mut network = Vec::new();
    if let Ok(out) = Command::new("ip").args(["-j", "addr"]).output() {
        if let Ok(arr) = serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout) {
            for iface in arr {
                let name = iface.get("ifname").and_then(|v| v.as_str()).unwrap_or("");
                if name == "lo" || name.is_empty() {
                    continue;
                }
                let mac = iface
                    .get("address")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let ipv4 = iface
                    .get("addr_info")
                    .and_then(|v| v.as_array())
                    .and_then(|infos| {
                        infos.iter().find_map(|a| {
                            if a.get("family").and_then(|f| f.as_str()) == Some("inet") {
                                a.get("local").and_then(|l| l.as_str()).map(String::from)
                            } else {
                                None
                            }
                        })
                    });
                if let Some(ip) = ipv4 {
                    network.push(NetworkInfo {
                        name: name.to_string(),
                        mac,
                        ipv4: ip,
                    });
                }
            }
        }
    }

    Ok(HardwareSnapshot {
        collected_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        hostname,
        platform: "linux".into(),
        os: OsInfo {
            name: os_name,
            version: os_version,
            build: format!("Kernel {kernel}"),
            arch,
            uptime,
        },
        cpu: CpuInfo {
            name: cpu_name,
            manufacturer: cpu_vendor,
            cores,
            threads,
            base_clock,
        },
        motherboard: MotherboardInfo {
            manufacturer: if mb_vendor.is_empty() {
                "未知厂商".into()
            } else {
                mb_vendor
            },
            product: if mb_product.is_empty() {
                "未知主板".into()
            } else {
                mb_product
            },
            bios_version: if bios_ver.is_empty() {
                "未知".into()
            } else {
                bios_ver
            },
            bios_date,
        },
        memory: MemoryInfo {
            total_gb,
            modules: vec![MemoryModule {
                slot: "System".into(),
                manufacturer: "物理内存总计".into(),
                capacity_gb: total_gb,
                speed_mhz: None,
                part_number: "Windows 下将显示每条插槽明细".into(),
            }],
        },
        gpus,
        disks,
        monitors,
        network,
    })
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn fallback_snapshot() -> HardwareSnapshot {
    HardwareSnapshot {
        collected_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        hostname: "unknown".into(),
        platform: std::env::consts::OS.into(),
        os: OsInfo {
            name: std::env::consts::OS.into(),
            version: String::new(),
            build: String::new(),
            arch: std::env::consts::ARCH.into(),
            uptime: String::new(),
        },
        cpu: CpuInfo {
            name: "Unknown".into(),
            manufacturer: String::new(),
            cores: 0,
            threads: 0,
            base_clock: String::new(),
        },
        motherboard: MotherboardInfo {
            manufacturer: String::new(),
            product: String::new(),
            bios_version: String::new(),
            bios_date: String::new(),
        },
        memory: MemoryInfo {
            total_gb: 0.0,
            modules: vec![],
        },
        gpus: vec![],
        disks: vec![],
        monitors: vec![],
        network: vec![],
    }
}
