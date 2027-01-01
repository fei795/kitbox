use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolCategory {
    Cpu,
    Memory,
    Gpu,
    Disk,
    System,
    Other,
}

impl ToolCategory {
    pub fn label(&self) -> &'static str {
        match self {
            ToolCategory::Cpu => "CPU 工具",
            ToolCategory::Memory => "内存工具",
            ToolCategory::Gpu => "显卡工具",
            ToolCategory::Disk => "磁盘工具",
            ToolCategory::System => "综合工具",
            ToolCategory::Other => "其他工具",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UpdateSource {
    ScoopExtras {
        slug: String,
        #[serde(default)]
        variant_suffix: Option<String>,
    },
    GitHubRelease {
        owner: String,
        repo: String,
        asset_regex: String,
    },
    DirectArchive {
        version: String,
        url: String,
        sha256: Option<String>,
        provider: String,
    },
    Manual,
}

impl UpdateSource {
    pub fn display_label(&self) -> String {
        match self {
            UpdateSource::ScoopExtras {
                slug,
                variant_suffix: Some(v),
            } => format!("Scoop ({slug} · {v})"),
            UpdateSource::ScoopExtras { slug, .. } => format!("Scoop Extras ({slug})"),
            UpdateSource::GitHubRelease { owner, repo, .. } => format!("GitHub ({owner}/{repo})"),
            UpdateSource::DirectArchive { provider, .. } => provider.clone(),
            UpdateSource::Manual => "手动 / 本地导入".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub category: ToolCategory,
    pub homepage: String,
    pub executable_candidates: Vec<String>,
    pub default_admin: bool,
    pub persist: Vec<String>,
    pub update_source: UpdateSource,
    #[serde(default)]
    pub is_custom: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolRuntimeState {
    pub installed: bool,
    pub installed_version: Option<String>,
    pub install_dir: Option<String>,
    pub executable_path: Option<String>,
    pub locked: bool,
    pub favorite: bool,
    pub last_updated_at: Option<String>,
    pub source_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteReleaseInfo {
    pub version: String,
    pub download_url: String,
    pub sha256: Option<String>,
    pub extract_dir: Option<String>,
    pub rename_to: Option<String>,
    pub force_archive_ext: Option<String>,
    pub extra_persist: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolView {
    pub definition: ToolDefinition,
    pub state: ToolRuntimeState,
    pub remote_version: Option<String>,
    pub update_available: bool,
    pub check_error: Option<String>,
    pub source_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub tools_dir: String,
    pub proxy_url: Option<String>,
    pub github_mirror: Option<String>,
    pub theme: String,
    pub view_mode: String,
    pub check_updates_on_startup: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedStore {
    pub settings: AppSettings,
    pub tool_states: HashMap<String, ToolRuntimeState>,
    #[serde(default)]
    pub custom_tools: Vec<ToolDefinition>,
    #[serde(default)]
    pub cached_remote: HashMap<String, RemoteReleaseInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub tool_id: String,
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: Option<f32>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomToolInput {
    pub name: String,
    pub subtitle: String,
    pub category: ToolCategory,
    pub executable_path: String,
    pub default_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsInfo {
    pub name: String,
    pub version: String,
    pub build: String,
    pub arch: String,
    pub uptime: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub name: String,
    pub manufacturer: String,
    pub cores: u32,
    pub threads: u32,
    pub base_clock: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MotherboardInfo {
    pub manufacturer: String,
    pub product: String,
    pub bios_version: String,
    pub bios_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryModule {
    pub slot: String,
    pub manufacturer: String,
    pub capacity_gb: f64,
    pub speed_mhz: Option<u32>,
    #[serde(default)]
    pub memory_type: String,
    pub part_number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_gb: f64,
    pub modules: Vec<MemoryModule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub name: String,
    pub manufacturer: String,
    pub vram: String,
    pub driver_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub model: String,
    pub size_gb: f64,
    pub interface_type: String,
    pub media_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub name: String,
    pub resolution: String,
    pub refresh_rate: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInfo {
    pub name: String,
    pub mac: String,
    pub ipv4: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareSnapshot {
    pub collected_at: String,
    pub hostname: String,
    pub platform: String,
    pub os: OsInfo,
    pub cpu: CpuInfo,
    pub motherboard: MotherboardInfo,
    pub memory: MemoryInfo,
    pub gpus: Vec<GpuInfo>,
    pub disks: Vec<DiskInfo>,
    pub monitors: Vec<MonitorInfo>,
    pub network: Vec<NetworkInfo>,
}
