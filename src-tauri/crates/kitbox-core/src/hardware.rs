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

/// Decodes SMBIOS memory type codes into human-readable DDR generation strings.
pub fn decode_smbios_memory_type(code: u32) -> &'static str {
    match code {
        20 => "DDR",
        21 => "DDR2",
        24 => "DDR3",
        26 => "DDR4",
        27 => "LPDDR",
        28 => "LPDDR2",
        29 => "LPDDR3",
        30 => "LPDDR4",
        34 => "DDR5",
        35 => "LPDDR5",
        36 => "LPDDR5X",
        _ => "",
    }
}

/// Cleans SMBIOS memory manufacturer / part-number strings:
/// - rejects garbage placeholders like "Unknown", "0000", "Undefined", "To Be Filled By O.E.M."
/// - decodes common JEDEC hex vendor IDs (e.g., 802C -> Micron, 80AD -> SK Hynix, 80CE -> Samsung)
/// - infers brand from well-known PartNumber prefixes when BIOS omits manufacturer
pub fn normalize_memory_module(mut m: MemoryModule) -> MemoryModule {
    m.slot = clean_smbios_field(&m.slot);
    if m.slot.is_empty() {
        m.slot = "DIMM".to_string();
    }
    m.part_number = clean_smbios_field(&m.part_number);
    m.memory_type = clean_smbios_field(&m.memory_type);

    let raw_mfr = clean_smbios_field(&m.manufacturer);
    let resolved = decode_jedec_vendor(&raw_mfr)
        .map(String::from)
        .or_else(|| {
            if !raw_mfr.is_empty() && !looks_like_hex_id(&raw_mfr) {
                Some(raw_mfr.clone())
            } else {
                None
            }
        })
        .or_else(|| infer_vendor_from_part_number(&m.part_number).map(String::from))
        .unwrap_or_else(|| {
            if !m.memory_type.is_empty() {
                format!("{} 内存", m.memory_type)
            } else {
                "物理内存".to_string()
            }
        });

    m.manufacturer = resolved;
    m
}

fn clean_smbios_field(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_lowercase();
    let is_garbage = matches!(
        lower.as_str(),
        "unknown"
            | "undefined"
            | "none"
            | "n/a"
            | "null"
            | "not specified"
            | "not present"
            | "to be filled by o.e.m."
            | "default string"
            | "system manufacturer"
            | "manufacturer"
            | "partnum"
            | "part number"
            | "sernum"
            | "0"
            | "00"
            | "0000"
            | "00000000"
            | "ffff"
    ) || lower.starts_with("manufacturer0")
        || lower.starts_with("partnum0")
        || lower.starts_with("array1_partnumber")
        || lower.chars().all(|c| c == '0' || c == 'f' || c == ' ');

    if is_garbage {
        String::new()
    } else {
        trimmed.to_string()
    }
}

fn looks_like_hex_id(s: &str) -> bool {
    let clean = s.trim_start_matches("0x").trim_start_matches("0X");
    (clean.len() == 4 || clean.len() == 8) && clean.chars().all(|c| c.is_ascii_hexdigit())
}

fn decode_jedec_vendor(raw: &str) -> Option<&'static str> {
    if raw.is_empty() {
        return None;
    }
    let upper = raw
        .trim()
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .to_uppercase();
    match upper.as_str() {
        "802C" | "002C" | "2C00" | "MICRON" | "MICRON TECHNOLOGY" => Some("Micron"),
        "80AD" | "00AD" | "AD00" | "HYNIX" | "SK HYNIX" | "HYUNDAI ELECTRONICS" => Some("SK Hynix"),
        "80CE" | "00CE" | "CE00" | "SAMSUNG" => Some("Samsung"),
        "0198" | "8198" | "9801" | "KINGSTON" => Some("Kingston"),
        "029E" | "9E02" | "CORSAIR" => Some("Corsair"),
        "04CD" | "CD04" | "0420" | "G.SKILL" | "GSKILL" | "G SKILL" => Some("G.Skill"),
        "04CB" | "CB04" | "ADATA" | "A-DATA" | "ADATA TECHNOLOGY" => Some("ADATA"),
        "059B" | "859B" | "9B05" | "CRUCIAL" | "CRUCIAL TECHNOLOGY" => Some("Crucial"),
        "014F" | "4F01" | "TRANSCEND" => Some("Transcend"),
        "02FE" | "ELPIDA" => Some("Elpida"),
        "830B" | "030B" | "NANYA" | "NANYA TECHNOLOGY" => Some("Nanya"),
        "0761" | "8761" | "KINGBANK" => Some("KingBank 金百达"),
        "06F1" | "NETAC" => Some("Netac 朗科"),
        "8A91" | "8634" | "GLOWAY" => Some("Gloway 光威"),
        "04EF" | "TEAM" | "TEAM GROUP" | "TEAMGROUP" => Some("TeamGroup 十铨"),
        "017A" | "APACER" => Some("Apacer 宇瞻"),
        "85F7" | "KLEVV" | "ESSENCORE" => Some("KLEVV 科赋"),
        "0502" | "PATRIOT" => Some("Patriot 博帝"),
        "8909" | "CXMT" => Some("CXMT 长鑫"),
        _ => None,
    }
}

fn infer_vendor_from_part_number(part: &str) -> Option<&'static str> {
    if part.is_empty() {
        return None;
    }
    let up = part.to_uppercase();
    if up.starts_with("F5-") || up.starts_with("F4-") || up.starts_with("F3-") {
        Some("G.Skill")
    } else if up.starts_with("CMK")
        || up.starts_with("CMH")
        || up.starts_with("CMW")
        || up.starts_with("CMP")
        || up.starts_with("CMT")
    {
        Some("Corsair")
    } else if up.starts_with("KF")
        || up.starts_with("KVR")
        || up.starts_with("KHX")
        || up.starts_with("KSM")
        || up.starts_with("HX4")
        || up.starts_with("HX5")
    {
        Some("Kingston")
    } else if up.starts_with("CT")
        || up.starts_with("BL")
        || up.starts_with("CP2K")
        || up.starts_with("CP16")
        || up.starts_with("CP32")
    {
        Some("Crucial")
    } else if up.starts_with("HMCG")
        || up.starts_with("HMA")
        || up.starts_with("HMT")
        || up.starts_with("H5CG")
    {
        Some("SK Hynix")
    } else if up.starts_with("M378")
        || up.starts_with("M471")
        || up.starts_with("M323")
        || up.starts_with("M425")
    {
        Some("Samsung")
    } else if up.starts_with("AX5")
        || up.starts_with("AX4")
        || up.starts_with("AD4")
        || up.starts_with("AD5")
    {
        Some("ADATA")
    } else if up.starts_with("MTA") || up.starts_with("MTC") {
        Some("Micron")
    } else if up.starts_with("KBM") || up.starts_with("KBR") || up.starts_with("KP5") || up.starts_with("KP4") {
        Some("KingBank 金百达")
    } else if up.starts_with("TF") || up.starts_with("TED") || up.starts_with("FF3") || up.starts_with("FF4") || up.starts_with("FLBD") {
        Some("TeamGroup 十铨")
    } else if up.starts_with("KD5") || up.starts_with("KD4") {
        Some("KLEVV 科赋")
    } else if up.starts_with("PV") {
        Some("Patriot 博帝")
    } else {
        None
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
                let ddr = if m.memory_type.is_empty() || m.manufacturer.contains(&m.memory_type) {
                    String::new()
                } else {
                    format!(" {}", m.memory_type)
                };
                let speed = m
                    .speed_mhz
                    .map(|s| format!(" {s}MHz"))
                    .unwrap_or_default();
                format!("{} {:.0}GB{}{}", m.manufacturer, m.capacity_gb, ddr, speed)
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
  $spd = if ($_.ConfiguredClockSpeed -gt 0) { [int]$_.ConfiguredClockSpeed } elseif ($_.Speed -gt 0) { [int]$_.Speed } else { $null }
  $slotName = ([string]$_.DeviceLocator).Trim()
  if (-not $slotName) { $slotName = ([string]$_.BankLabel).Trim() }
  @{
    slot = $slotName
    manufacturer = ([string]$_.Manufacturer).Trim()
    capacity_gb = [math]::Round($_.Capacity / 1GB, 2)
    speed_mhz = $spd
    smbios_type = [int]$_.SMBIOSMemoryType
    part_number = ([string]$_.PartNumber).Trim()
  }
})

# Read 64-bit qwMemorySize from Display adapter registry keys to avoid Win32_VideoController 4GB uint32 cap
$regVramMap = @{}
Get-ItemProperty "HKLM:\SYSTEM\ControlSet001\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*" | ForEach-Object {
  $desc = ([string]$_.DriverDesc).Trim()
  $qw = $_.'HardwareInformation.qwMemorySize'
  if ($desc -and $qw -is [long] -and $qw -gt 0) {
    $regVramMap[$desc] = $qw
  }
}

$gpus = @(Get-CimInstance Win32_VideoController | ForEach-Object {
  $gName = ([string]$_.Name).Trim()
  $vramBytes = if ($regVramMap.ContainsKey($gName)) { [double]$regVramMap[$gName] } else { [double]$_.AdapterRAM }
  $vramGb = if ($vramBytes -gt 0) { "{0:N1} GB" -f ($vramBytes / 1GB) } else { "集成/共享显存" }
  @{
    name = $gName
    manufacturer = ([string]$_.AdapterCompatibility).Trim()
    vram = $vramGb
    driver_version = ([string]$_.DriverVersion).Trim()
  }
})

$disks = @(Get-CimInstance Win32_DiskDrive | ForEach-Object {
  @{
    model = ([string]$_.Model).Trim()
    size_gb = [math]::Round($_.Size / 1GB, 1)
    interface_type = ([string]$_.InterfaceType).Trim()
    media_type = ([string]$_.MediaType).Trim()
  }
})

$wmiMonNames = @(Get-CimInstance -Namespace root\wmi -ClassName WmiMonitorID | ForEach-Object {
  if ($_.UserFriendlyName) {
    (([char[]]($_.UserFriendlyName | Where-Object { $_ -ne 0 })) -join '').Trim()
  }
} | Where-Object { $_ })

$rawMons = @(Get-CimInstance Win32_VideoController | Where-Object { $_.CurrentHorizontalResolution -gt 0 })
$monitors = @()
for ($i = 0; $i -lt $rawMons.Count; $i++) {
  $mName = if ($i -lt $wmiMonNames.Count) { $wmiMonNames[$i] } else { ([string]$rawMons[$i].Name).Trim() }
  $monitors += @{
    name = $mName
    resolution = "$($rawMons[$i].CurrentHorizontalResolution) × $($rawMons[$i].CurrentVerticalResolution)"
    refresh_rate = "$($rawMons[$i].CurrentRefreshRate) Hz"
  }
}

$nets = @(Get-CimInstance Win32_NetworkAdapterConfiguration | Where-Object { $_.IPEnabled -and $_.IPAddress } | ForEach-Object {
  $ipv4 = ($_.IPAddress | Where-Object { $_ -match '^\d+\.\d+\.\d+\.\d+$' } | Select-Object -First 1)
  @{
    name = ([string]$_.Description).Trim()
    mac = ([string]$_.MACAddress).Trim()
    ipv4 = ([string]$ipv4).Trim()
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

    let raw_modules = parsed
        .pointer("/memory/modules")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let modules: Vec<MemoryModule> = raw_modules
        .into_iter()
        .map(|v| {
            let smbios_code = v.get("smbios_type").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            let module = MemoryModule {
                slot: v.get("slot").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                manufacturer: v
                    .get("manufacturer")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                capacity_gb: v.get("capacity_gb").and_then(|x| x.as_f64()).unwrap_or(0.0),
                speed_mhz: v
                    .get("speed_mhz")
                    .and_then(|x| x.as_u64())
                    .map(|n| n as u32),
                memory_type: decode_smbios_memory_type(smbios_code).to_string(),
                part_number: v
                    .get("part_number")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
            };
            normalize_memory_module(module)
        })
        .collect();

    let total_gb = parsed
        .pointer("/memory/total_gb")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);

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
        memory: MemoryInfo { total_gb, modules },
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

    let mb_vendor = read_trim("/sys/class/dmi/id/board_vendor");
    let mb_product = read_trim("/sys/class/dmi/id/board_name");
    let bios_ver = read_trim("/sys/class/dmi/id/bios_version");
    let bios_date = read_trim("/sys/class/dmi/id/bios_date");

    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let total_kb: f64 = meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|n| n.parse::<f64>().ok())
        .unwrap_or(0.0);
    let total_gb = (total_kb / 1024.0 / 1024.0 * 10.0).round() / 10.0;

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
                memory_type: String::new(),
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
