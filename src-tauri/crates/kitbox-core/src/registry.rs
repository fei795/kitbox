use crate::models::{ToolCategory, ToolDefinition, UpdateSource};

/// Curated 14-tool registry matching the user's 小工具清单.txt.
/// Every tool has a verified zero-rate-limit rolling update source.
pub fn builtin_tools() -> Vec<ToolDefinition> {
    vec![
        // ── CPU 工具 ──────────────────────────────────────────────
        ToolDefinition {
            id: "cpu-z".into(),
            name: "CPU-Z".into(),
            subtitle: "权威 CPU、主板、内存规格与实时频率检测".into(),
            category: ToolCategory::Cpu,
            homepage: "https://www.cpuid.com/softwares/cpu-z.html".into(),
            executable_candidates: vec!["cpuz_x64.exe".into(), "cpuz_x32.exe".into()],
            default_admin: true,
            persist: vec!["cpuz.ini".into()],
            update_source: UpdateSource::ScoopExtras {
                slug: "cpu-z".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
        ToolDefinition {
            id: "coretemp".into(),
            name: "Core Temp".into(),
            subtitle: "轻量级 CPU 每核心温度与功耗监控".into(),
            category: ToolCategory::Cpu,
            homepage: "https://www.alcpu.com/CoreTemp/".into(),
            executable_candidates: vec!["Core Temp.exe".into(), "CoreTemp.exe".into()],
            default_admin: true,
            persist: vec![
                "CoreTemp.ini".into(),
                "languages".into(),
                "plugins".into(),
            ],
            update_source: UpdateSource::ScoopExtras {
                slug: "coretemp".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
        // ── 内存工具 ──────────────────────────────────────────────
        ToolDefinition {
            id: "tm5".into(),
            name: "TestMem5 (TM5)".into(),
            subtitle: "内存超频与稳定性压力测试（保留自定义烤机配置）".into(),
            category: ToolCategory::Memory,
            homepage: "https://github.com/CoolCmd/TestMem5".into(),
            executable_candidates: vec!["TM5.exe".into(), "TestMem5.exe".into()],
            default_admin: true,
            persist: vec!["bin".into()],
            update_source: UpdateSource::GitHubRelease {
                owner: "CoolCmd".into(),
                repo: "TestMem5".into(),
                asset_regex: r"(?i)TestMem5.*\.(7z|zip)$".into(),
            },
            is_custom: false,
        },
        ToolDefinition {
            id: "zentimings".into(),
            name: "ZenTimings".into(),
            subtitle: "AMD Ryzen 平台内存全时序、电压与 FCLK/UCLK 查看器".into(),
            category: ToolCategory::Memory,
            homepage: "https://zentimings.com/".into(),
            executable_candidates: vec!["ZenTimings.exe".into()],
            default_admin: true,
            persist: vec!["ZenTimings.exe.config".into()],
            update_source: UpdateSource::GitHubRelease {
                owner: "irusanov".into(),
                repo: "ZenTimings".into(),
                asset_regex: r"(?i)ZenTimings.*\.zip$".into(),
            },
            is_custom: false,
        },
        // ── 显卡工具 ──────────────────────────────────────────────
        ToolDefinition {
            id: "gpu-z".into(),
            name: "GPU-Z".into(),
            subtitle: "显卡核心规格、显存颗粒、PCIe 通道与传感器检测".into(),
            category: ToolCategory::Gpu,
            homepage: "https://www.techpowerup.com/gpuz/".into(),
            executable_candidates: vec!["GPU-Z.exe".into()],
            default_admin: false,
            persist: vec![],
            update_source: UpdateSource::ScoopExtras {
                slug: "gpu-z".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
        ToolDefinition {
            id: "ddu".into(),
            name: "DDU".into(),
            subtitle: "Display Driver Uninstaller — 彻底清除显卡/声卡驱动残留".into(),
            category: ToolCategory::Gpu,
            homepage: "https://www.wagnardsoft.com/display-driver-uninstaller-ddu-".into(),
            executable_candidates: vec!["Display Driver Uninstaller.exe".into()],
            default_admin: true,
            persist: vec!["settings".into()],
            update_source: UpdateSource::ScoopExtras {
                slug: "ddu".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
        // ── 磁盘工具 ──────────────────────────────────────────────
        ToolDefinition {
            id: "crystaldiskinfo".into(),
            name: "CrystalDiskInfo Shizuku".into(),
            subtitle: "雫版 · SSD / HDD S.M.A.R.T. 健康度、通电时长与温度检测".into(),
            category: ToolCategory::Disk,
            homepage: "https://crystalmark.info/en/software/crystaldiskinfo/".into(),
            executable_candidates: vec![
                "DiskInfo64S.exe".into(),
                "DiskInfoA64S.exe".into(),
                "DiskInfo64.exe".into(),
                "DiskInfoA64.exe".into(),
            ],
            default_admin: true,
            persist: vec!["Smart".into(), "DiskInfo.ini".into()],
            update_source: UpdateSource::ScoopExtras {
                slug: "crystaldiskinfo".into(),
                variant_suffix: Some("Shizuku".into()),
            },
            is_custom: false,
        },
        ToolDefinition {
            id: "crystaldiskmark".into(),
            name: "CrystalDiskMark Shizuku".into(),
            subtitle: "雫版 · 固态与机械硬盘顺序 / 4K 随机读写基准跑分".into(),
            category: ToolCategory::Disk,
            homepage: "https://crystalmark.info/en/software/crystaldiskmark/".into(),
            executable_candidates: vec![
                "DiskMark64S.exe".into(),
                "DiskMarkA64S.exe".into(),
                "DiskMark64.exe".into(),
                "DiskMarkA64.exe".into(),
            ],
            default_admin: true,
            persist: vec![
                "DiskMark32.ini".into(),
                "DiskMark64.ini".into(),
                "DiskMark64S.ini".into(),
                "DiskMarkA64.ini".into(),
            ],
            update_source: UpdateSource::ScoopExtras {
                slug: "crystaldiskmark".into(),
                variant_suffix: Some("Shizuku".into()),
            },
            is_custom: false,
        },
        ToolDefinition {
            id: "diskgenius".into(),
            name: "DiskGenius".into(),
            subtitle: "专业磁盘分区管理、坏道检测、数据恢复与系统迁移".into(),
            category: ToolCategory::Disk,
            homepage: "https://www.diskgenius.cn/".into(),
            executable_candidates: vec!["DiskGenius.exe".into()],
            default_admin: true,
            persist: vec!["Options.ini".into()],
            update_source: UpdateSource::ScoopExtras {
                slug: "diskgenius".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
        // ── 综合工具 ──────────────────────────────────────────────
        ToolDefinition {
            id: "hwinfo".into(),
            name: "HWiNFO64".into(),
            subtitle: "硬核全平台传感器、供电功耗、总线与硬件拓扑监控".into(),
            category: ToolCategory::System,
            homepage: "https://www.hwinfo.com/".into(),
            executable_candidates: vec!["HWiNFO64.exe".into(), "HWiNFO32.exe".into()],
            default_admin: true,
            persist: vec!["HWiNFO64.INI".into()],
            update_source: UpdateSource::ScoopExtras {
                slug: "hwinfo".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
        ToolDefinition {
            id: "rtss".into(),
            name: "RTSS".into(),
            subtitle: "RivaTuner Statistics Server — 游戏内 / 桌面高精度 OSD 监控与锁帧（搭配 HWiNFO64）".into(),
            category: ToolCategory::System,
            homepage: "https://www.guru3d.com/download/rtss-rivatuner-statistics-server-download/".into(),
            executable_candidates: vec!["RTSS.exe".into()],
            default_admin: true,
            persist: vec![
                "Profiles".into(),
                "Plugins/Client/Overlays".into(),
                "Plugins/Client".into(),
                "EncoderServer.cfg".into(),
            ],
            update_source: UpdateSource::ScoopExtras {
                slug: "rtss".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
        // ── 其他工具 ──────────────────────────────────────────────
        ToolDefinition {
            id: "geekuninstaller".into(),
            name: "Geek Uninstaller".into(),
            subtitle: "轻量软件卸载利器，卸载后深度扫描清理注册表残留".into(),
            category: ToolCategory::Other,
            homepage: "https://geekuninstaller.com/".into(),
            executable_candidates: vec!["geek.exe".into(), "Geek Uninstaller.exe".into()],
            default_admin: true,
            persist: vec![],
            update_source: UpdateSource::ScoopExtras {
                slug: "geekuninstaller".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
        ToolDefinition {
            id: "rufus".into(),
            name: "Rufus".into(),
            subtitle: "高速 Windows / Linux 启动 U 盘镜像写入工具".into(),
            category: ToolCategory::Other,
            homepage: "https://rufus.ie/".into(),
            executable_candidates: vec!["rufus.exe".into()],
            default_admin: true,
            persist: vec!["Rufus".into(), "rufus.ini".into()],
            update_source: UpdateSource::ScoopExtras {
                slug: "rufus".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
        ToolDefinition {
            id: "ventoy".into(),
            name: "Ventoy".into(),
            subtitle: "新一代多系统启动 U 盘制作工具，拷贝 ISO 即可直接引导".into(),
            category: ToolCategory::Other,
            homepage: "https://www.ventoy.net/".into(),
            executable_candidates: vec![
                "Ventoy2Disk.exe".into(),
                "altexe/Ventoy2Disk_X64.exe".into(),
                "altexe/Ventoy2Disk_x64.exe".into(),
            ],
            default_admin: true,
            persist: vec!["log.txt".into(), "Ventoy2Disk.ini".into(), "ventoy.json".into()],
            update_source: UpdateSource::ScoopExtras {
                slug: "ventoy".into(),
                variant_suffix: None,
            },
            is_custom: false,
        },
    ]
}

/// Maps each built-in tool ID to its relative folder inside an extracted
/// 图吧工具箱202701 archive so users can optionally seed local copies in one click.
pub fn tuba_archive_subpath(tool_id: &str) -> Option<&'static str> {
    match tool_id {
        "cpu-z" => Some("tools/处理器工具/CPUZ"),
        "coretemp" => Some("tools/处理器工具/CoreTemp"),
        "tm5" => Some("tools/内存工具/tm5"),
        "zentimings" => Some("tools/内存工具/ZenTimings"),
        "gpu-z" => Some("tools/显卡工具/GPUZ"),
        "ddu" => Some("tools/显卡工具/DDU"),
        "crystaldiskinfo" => Some("tools/硬盘工具/CrystalDiskInfo"),
        "crystaldiskmark" => Some("tools/硬盘工具/CrystalDiskMark"),
        "diskgenius" => Some("tools/硬盘工具/DiskGenius"),
        "hwinfo" => Some("tools/综合检测/hwinfo"),
        "geekuninstaller" => Some("tools/其他工具/Geek Uninstaller"),
        "rufus" => Some("tools/其他工具/rufus"),
        "ventoy" => Some("tools/其他工具/ventoy"),
        _ => None,
    }
}
