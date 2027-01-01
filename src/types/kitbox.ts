export type ToolCategory =
  | "cpu"
  | "memory"
  | "gpu"
  | "disk"
  | "system"
  | "other";

export type NavSection = "hardware" | "all" | "favorites" | ToolCategory | "settings";

export type ViewMode = "grid" | "compact";

export type ThemeMode = "system" | "light" | "dark";

export type UpdateSource =
  | { type: "scoop_extras"; slug: string; variant_suffix?: string | null }
  | { type: "github_release"; owner: string; repo: string; asset_regex: string }
  | { type: "direct_archive"; version: string; url: string; sha256: string | null; provider: string }
  | { type: "manual" };

export interface ToolDefinition {
  id: string;
  name: string;
  subtitle: string;
  category: ToolCategory;
  homepage: string;
  executable_candidates: string[];
  default_admin: boolean;
  persist: string[];
  update_source: UpdateSource;
  is_custom: boolean;
}

export interface ToolRuntimeState {
  installed: boolean;
  installed_version: string | null;
  install_dir: string | null;
  executable_path: string | null;
  locked: boolean;
  favorite: boolean;
  last_updated_at: string | null;
  source_note: string | null;
}

export interface ToolView {
  definition: ToolDefinition;
  state: ToolRuntimeState;
  remote_version: string | null;
  update_available: boolean;
  check_error: string | null;
  source_label: string;
}

export interface AppSettings {
  tools_dir: string;
  proxy_url: string | null;
  github_mirror: string | null;
  theme: ThemeMode;
  view_mode: ViewMode;
  check_updates_on_startup: boolean;
}

export interface DownloadProgress {
  tool_id: string;
  stage: "resolving" | "downloading" | "verifying" | "extracting" | "done" | "error";
  downloaded_bytes: number;
  total_bytes: number | null;
  percent: number | null;
  message: string;
}

export interface CustomToolInput {
  name: string;
  subtitle: string;
  category: ToolCategory;
  executable_path: string;
  default_admin: boolean;
}

export interface HardwareSnapshot {
  collected_at: string;
  hostname: string;
  platform: string;
  os: {
    name: string;
    version: string;
    build: string;
    arch: string;
    uptime: string;
  };
  cpu: {
    name: string;
    manufacturer: string;
    cores: number;
    threads: number;
    base_clock: string;
  };
  motherboard: {
    manufacturer: string;
    product: string;
    bios_version: string;
    bios_date: string;
  };
  memory: {
    total_gb: number;
    modules: {
      slot: string;
      manufacturer: string;
      capacity_gb: number;
      speed_mhz: number | null;
      memory_type?: string;
      part_number: string;
    }[];
  };
  gpus: {
    name: string;
    manufacturer: string;
    vram: string;
    driver_version: string;
  }[];
  disks: {
    model: string;
    size_gb: number;
    interface_type: string;
    media_type: string;
  }[];
  monitors: {
    name: string;
    resolution: string;
    refresh_rate: string;
  }[];
  network: {
    name: string;
    mac: string;
    ipv4: string;
  }[];
}

export const CATEGORY_META: { id: ToolCategory; label: string; short: string }[] = [
  { id: "cpu", label: "CPU 工具", short: "CPU" },
  { id: "memory", label: "内存工具", short: "内存" },
  { id: "gpu", label: "显卡工具", short: "显卡" },
  { id: "disk", label: "磁盘工具", short: "磁盘" },
  { id: "system", label: "综合工具", short: "综合" },
  { id: "other", label: "其他工具", short: "其他" },
];
