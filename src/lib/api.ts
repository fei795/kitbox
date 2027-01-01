import {
  AppSettings,
  CustomToolInput,
  DownloadProgress,
  HardwareSnapshot,
  ToolView,
} from "../types/kitbox";

export const isTauriRuntime = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

// ── Browser Preview Mock Bridge (allows instant UI preview via `npm run dev` on Linux) ──
let mockSettings: AppSettings = {
  tools_dir: "D:\\KitBox\\tools",
  proxy_url: null,
  github_mirror: null,
  theme: "system",
  view_mode: "grid",
  check_updates_on_startup: true,
};

let mockTools: ToolView[] = [
  makeMock("cpu-z", "CPU-Z", "权威 CPU、主板、内存规格与实时频率检测", "cpu", "Scoop Extras (cpu-z)", true, "3.01.0", "3.02.1", true),
  makeMock("coretemp", "Core Temp", "轻量级 CPU 每核心温度与功耗监控", "cpu", "Scoop Extras (coretemp)", true, "1.21", "1.21", false),
  makeMock("smudebugtool", "SMUDebugTool", "AMD Ryzen PBO / Curve Optimizer 分核负压与 SMU 调试工具", "cpu", "GitHub (irusanov/SMUDebugTool)", false, null, "1.45", false),
  makeMock("y-cruncher", "y-cruncher", "硬核 CPU / IMC / 内存稳定性压测（VT3 / VST / N63）与圆周率跑分", "cpu", "GitHub (Mysticial/y-cruncher)", false, null, "0.8.7.9547b", false),
  makeMock("cinebench-r23", "Cinebench R23", "经典 CPU 单核 / 多核渲染性能基准测试与 10 分钟稳定性烤机", "cpu", "Maxon 官方直链", false, null, "23.200", false),
  makeMock("tm5", "TestMem5 (TM5)", "内存超频与稳定性压力测试（保留自定义烤机配置）", "memory", "GitHub (CoolCmd/TestMem5)", true, "0.13.1", "0.13.1", false),
  makeMock("zentimings", "ZenTimings", "AMD Ryzen 平台内存全时序、电压与 FCLK/UCLK 查看器", "memory", "GitHub (irusanov/ZenTimings)", false, null, "144.797", false),
  makeMock("gpu-z", "GPU-Z", "显卡核心规格、显存颗粒、PCIe 通道与传感器检测", "gpu", "Scoop Extras (gpu-z)", true, "2.71.0", "2.72.0", true),
  makeMock("ddu", "DDU", "Display Driver Uninstaller — 彻底清除显卡/声卡驱动残留", "gpu", "Scoop Extras (ddu)", false, null, "18.1.6.4", false),
  makeMock("crystaldiskinfo", "CrystalDiskInfo Shizuku", "雫版 · SSD / HDD S.M.A.R.T. 健康度、通电时长与温度检测", "disk", "Scoop (crystaldiskinfo · Shizuku)", true, "9.9.6-Shizuku", "9.9.6-Shizuku", true),
  makeMock("crystaldiskmark", "CrystalDiskMark Shizuku", "雫版 · 固态与机械硬盘顺序 / 4K 随机读写基准跑分", "disk", "Scoop (crystaldiskmark · Shizuku)", true, "9.0.2-Shizuku", "9.0.4-Shizuku", false),
  makeMock("diskgenius", "DiskGenius", "专业磁盘分区管理、坏道检测、数据恢复与系统迁移", "disk", "Scoop Extras (diskgenius)", true, "本地导入", "6.3.0.1909", false, true),
  makeMock("hwinfo", "HWiNFO64", "硬核全平台传感器、供电功耗、总线与硬件拓扑监控", "system", "Scoop Extras (hwinfo)", true, "8.68-6090", "8.70-6150", true),
  makeMock("rtss", "RTSS", "RivaTuner Statistics Server — 游戏内 / 桌面高精度 OSD 监控与锁帧（搭配 HWiNFO64）", "system", "Scoop Extras (rtss)", false, null, "7.3.7", true),
  makeMock("geekuninstaller", "Geek Uninstaller", "轻量软件卸载利器，卸载后深度扫描清理注册表残留", "other", "Scoop Extras (geekuninstaller)", true, "1.6.1.201", "1.6.1.201", false),
  makeMock("rufus", "Rufus", "高速 Windows / Linux 启动 U 盘镜像写入工具", "other", "Scoop Extras (rufus)", false, null, "4.16", false),
  makeMock("ventoy", "Ventoy", "新一代多系统启动 U 盘制作工具，拷贝 ISO 即可直接引导", "other", "Scoop Extras (ventoy)", false, null, "1.1.19", false),
];

function makeMock(
  id: string,
  name: string,
  subtitle: string,
  category: ToolView["definition"]["category"],
  sourceLabel: string,
  installed: boolean,
  localVer: string | null,
  remoteVer: string | null,
  favorite = false,
  locked = false
): ToolView {
  return {
    definition: {
      id,
      name,
      subtitle,
      category,
      homepage: "https://github.com",
      executable_candidates: [`${id}.exe`],
      default_admin: true,
      persist: [],
      update_source: { type: "manual" },
      is_custom: false,
    },
    state: {
      installed,
      installed_version: localVer,
      install_dir: installed ? `D:\\KitBox\\tools\\${id}` : null,
      executable_path: installed ? `D:\\KitBox\\tools\\${id}\\${id}.exe` : null,
      locked,
      favorite,
      last_updated_at: installed ? "2027-01-01 08:15" : null,
      source_note: installed ? sourceLabel : null,
    },
    remote_version: remoteVer,
    update_available: Boolean(installed && !locked && localVer && remoteVer && localVer !== remoteVer),
    check_error: null,
    source_label: sourceLabel,
  };
}

const mockHardware: HardwareSnapshot = {
  collected_at: new Date().toLocaleString("zh-CN"),
  hostname: "KITBOX-PREVIEW",
  platform: "browser-preview",
  os: {
    name: "Windows 11 专业版 (预览模式)",
    version: "24H2",
    build: "Build 26100",
    arch: "64-bit",
    uptime: "2 天 6 小时 18 分钟",
  },
  cpu: {
    name: "AMD Ryzen 7 9800X3D 8-Core Processor",
    manufacturer: "AuthenticAMD",
    cores: 8,
    threads: 16,
    base_clock: "4.70 GHz",
  },
  motherboard: {
    manufacturer: "ASUSTeK COMPUTER INC.",
    product: "ROG STRIX B650E-F GAMING WIFI",
    bios_version: "3067",
    bios_date: "2026-11-18",
  },
  memory: {
    total_gb: 32,
    modules: [
      { slot: "DIMM_A2", manufacturer: "G.Skill", capacity_gb: 16, speed_mhz: 6000, memory_type: "DDR5", part_number: "F5-6000J2836G16G" },
      { slot: "DIMM_B2", manufacturer: "G.Skill", capacity_gb: 16, speed_mhz: 6000, memory_type: "DDR5", part_number: "F5-6000J2836G16G" },
    ],
  },
  gpus: [
    { name: "NVIDIA GeForce RTX 4080 SUPER", manufacturer: "NVIDIA", vram: "16.0 GB", driver_version: "572.42" },
  ],
  disks: [
    { model: "KIOXIA-EXCERIA PRO SSD 2TB", size_gb: 2000, interface_type: "NVMe", media_type: "SSD" },
    { model: "INTEL OPTANE 905P 960GB", size_gb: 960, interface_type: "NVMe", media_type: "SSD" },
  ],
  monitors: [
    { name: "ROG PG27UCDM", resolution: "3840 × 2160", refresh_rate: "240 Hz" },
  ],
  network: [
    { name: "Intel Ethernet Controller I225-V", mac: "A8:A1:59:12:34:56", ipv4: "192.168.1.108" },
  ],
};

let progressListeners: ((p: DownloadProgress) => void)[] = [];

export const api = {
  async getTools(): Promise<ToolView[]> {
    if (isTauriRuntime()) return tauriInvoke("get_tools");
    return structuredClone(mockTools);
  },

  async checkUpdates(toolId?: string): Promise<ToolView[]> {
    if (isTauriRuntime()) return tauriInvoke("check_updates", { toolId: toolId ?? null });
    await new Promise((r) => setTimeout(r, 450));
    return structuredClone(mockTools);
  },

  async installOrUpdateTool(toolId: string): Promise<ToolView[]> {
    if (isTauriRuntime()) return tauriInvoke("install_or_update_tool", { toolId });
    const emit = (p: DownloadProgress) => progressListeners.forEach((fn) => fn(p));
    const idx = mockTools.findIndex((t) => t.definition.id === toolId);
    if (idx < 0) return structuredClone(mockTools);
    const name = mockTools[idx].definition.name;
    const ver = mockTools[idx].remote_version || "1.0.0";
    for (const pct of [15, 45, 78, 100]) {
      emit({
        tool_id: toolId,
        stage: pct < 100 ? "downloading" : "extracting",
        downloaded_bytes: pct * 42000,
        total_bytes: 4200000,
        percent: pct,
        message: pct < 100 ? `正在下载 ${name} v${ver}...` : "正在解压并保留现有配置...",
      });
      await new Promise((r) => setTimeout(r, 220));
    }
    mockTools[idx] = {
      ...mockTools[idx],
      state: {
        ...mockTools[idx].state,
        installed: true,
        installed_version: ver,
        install_dir: `D:\\KitBox\\tools\\${toolId}`,
        executable_path: `D:\\KitBox\\tools\\${toolId}\\${toolId}.exe`,
        last_updated_at: new Date().toLocaleTimeString("zh-CN"),
      },
      update_available: false,
    };
    emit({
      tool_id: toolId,
      stage: "done",
      downloaded_bytes: 4200000,
      total_bytes: 4200000,
      percent: 100,
      message: `${name} v${ver} 更新完成`,
    });
    return structuredClone(mockTools);
  },

  async launchTool(toolId: string, asAdmin?: boolean): Promise<string> {
    if (isTauriRuntime()) return tauriInvoke("launch_tool", { toolId, asAdmin: asAdmin ?? null });
    const t = mockTools.find((x) => x.definition.id === toolId);
    return `浏览器预览模式：Windows 上将${asAdmin ? "以管理员权限" : ""}启动 ${t?.definition.name ?? toolId}`;
  },

  async uninstallTool(toolId: string): Promise<ToolView[]> {
    if (isTauriRuntime()) return tauriInvoke("uninstall_tool", { toolId });
    mockTools = mockTools.map((t) =>
      t.definition.id === toolId
        ? {
            ...t,
            state: { ...t.state, installed: false, installed_version: null, executable_path: null },
            update_available: false,
          }
        : t
    );
    return structuredClone(mockTools);
  },

  async openToolFolder(toolId: string): Promise<void> {
    if (isTauriRuntime()) return tauriInvoke("open_tool_folder", { toolId });
  },

  async openToolsRoot(): Promise<void> {
    if (isTauriRuntime()) return tauriInvoke("open_tools_root");
  },

  async toggleLock(toolId: string): Promise<ToolView[]> {
    if (isTauriRuntime()) return tauriInvoke("toggle_tool_lock", { toolId });
    mockTools = mockTools.map((t) => {
      if (t.definition.id !== toolId) return t;
      const locked = !t.state.locked;
      return {
        ...t,
        state: { ...t.state, locked },
        update_available: Boolean(
          t.state.installed && !locked && t.state.installed_version && t.remote_version && t.state.installed_version !== t.remote_version
        ),
      };
    });
    return structuredClone(mockTools);
  },

  async toggleFavorite(toolId: string): Promise<ToolView[]> {
    if (isTauriRuntime()) return tauriInvoke("toggle_tool_favorite", { toolId });
    mockTools = mockTools.map((t) =>
      t.definition.id === toolId ? { ...t, state: { ...t.state, favorite: !t.state.favorite } } : t
    );
    return structuredClone(mockTools);
  },

  async addCustomTool(input: CustomToolInput): Promise<ToolView[]> {
    if (isTauriRuntime()) return tauriInvoke("add_custom_tool", { input });
    const id = `custom-${Date.now()}`;
    mockTools.push(makeMock(id, input.name, input.subtitle, input.category, "手动添加", true, "本地工具", null, false, true));
    return structuredClone(mockTools);
  },

  async removeCustomTool(toolId: string): Promise<ToolView[]> {
    if (isTauriRuntime()) return tauriInvoke("remove_custom_tool", { toolId });
    mockTools = mockTools.filter((t) => t.definition.id !== toolId);
    return structuredClone(mockTools);
  },

  async importToolFolder(toolId: string, sourceDir: string, lockVersion: boolean): Promise<ToolView[]> {
    if (isTauriRuntime()) return tauriInvoke("import_tool_folder", { toolId, sourceDir, lockVersion });
    mockTools = mockTools.map((t) =>
      t.definition.id === toolId
        ? {
            ...t,
            state: {
              ...t.state,
              installed: true,
              installed_version: "本地导入",
              install_dir: sourceDir,
              locked: lockVersion,
            },
            update_available: false,
          }
        : t
    );
    return structuredClone(mockTools);
  },

  async importTubaFolder(tubaRoot: string, lockImported: boolean): Promise<string[]> {
    if (isTauriRuntime()) return tauriInvoke("import_tuba_folder", { tubaRoot, lockImported });
    return ["CPU-Z", "AIDA64", "DiskGenius"];
  },

  async getHardwareSnapshot(): Promise<HardwareSnapshot> {
    if (isTauriRuntime()) return tauriInvoke("get_hardware_snapshot");
    return structuredClone(mockHardware);
  },

  async formatHardwareSpec(snapshot: HardwareSnapshot): Promise<string> {
    if (isTauriRuntime()) return tauriInvoke("format_hardware_spec", { snapshot });
    return `=== 硬件配置清单 (${snapshot.hostname}) ===\n系统: ${snapshot.os.name}\nCPU : ${snapshot.cpu.name}\n主板: ${snapshot.motherboard.manufacturer} ${snapshot.motherboard.product}\n内存: ${snapshot.memory.total_gb} GB\n显卡: ${snapshot.gpus.map((g) => g.name).join(" / ")}\n硬盘: ${snapshot.disks.map((d) => `${d.model} (${d.size_gb}GB)`).join(" / ")}`;
  },

  async getSettings(): Promise<AppSettings> {
    if (isTauriRuntime()) return tauriInvoke("get_settings");
    return structuredClone(mockSettings);
  },

  async saveSettings(settings: AppSettings): Promise<AppSettings> {
    if (isTauriRuntime()) return tauriInvoke("save_settings", { settings });
    mockSettings = structuredClone(settings);
    return structuredClone(mockSettings);
  },

  async pickFolder(title: string): Promise<string | null> {
    if (!isTauriRuntime()) return null;
    const { open } = await import("@tauri-apps/plugin-dialog");
    const selected = await open({ directory: true, multiple: false, title });
    return typeof selected === "string" ? selected : null;
  },

  async pickExecutable(title: string): Promise<string | null> {
    if (!isTauriRuntime()) return null;
    const { open } = await import("@tauri-apps/plugin-dialog");
    const selected = await open({
      directory: false,
      multiple: false,
      title,
      filters: [{ name: "可执行文件", extensions: ["exe", "bat", "cmd", "lnk"] }],
    });
    return typeof selected === "string" ? selected : null;
  },

  async onProgress(handler: (p: DownloadProgress) => void): Promise<() => void> {
    if (isTauriRuntime()) {
      const { listen } = await import("@tauri-apps/api/event");
      return listen<DownloadProgress>("tool-progress", (e) => handler(e.payload));
    }
    progressListeners.push(handler);
    return () => {
      progressListeners = progressListeners.filter((fn) => fn !== handler);
    };
  },
};
