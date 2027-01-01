# KitBox

轻量、极简、支持小工具独立滚动更新的 Windows 硬件与系统工具箱（基于 **Tauri 2 + Rust + React**）。

## 核心特性

- **极简克制**：仅精选 6 大分类共 **17 款高频工具**（CPU-Z、Core Temp、SMUDebugTool、y-cruncher、Cinebench R23、TM5、ZenTimings、GPU-Z、DDU、CrystalDiskInfo Shizuku、CrystalDiskMark Shizuku、DiskGenius、HWiNFO64、RTSS、Geek Uninstaller、Rufus、Ventoy），无广告、无推广脚本、无多余内置重功能。
- **启动器与工具彻底解耦，独立滚动更新**：
  - 12 款工具直连 `ScoopInstaller/Extras` 清单，2 款（TM5 / ZenTimings）直连 GitHub Release（绕开 GitHub API 匿名限流）。
  - Rust 后端内置 `zip` 与 `sevenz-rust2`（支持 `.zip`、`.7z` 以及 DDU 的 7z 自解压 `.exe`），无需在系统里预装 7-Zip。
  - 更新前校验 SHA-256，替换时自动保留每个工具的配置文件（`DiskInfo.ini`、TM5 `bin/` 配置、`HWiNFO64.INI`、RTSS `Profiles/`、`rufus.ini`、`ventoy.json` 等）。
  - 支持单工具**版本锁定**、**从本地文件夹导入**，以及从已解压的**图吧工具箱一键迁入**。
- **Win11 Fluent UI**：支持 Mica 材质（Windows 11）、浅/深色主题、侧栏分类导航 + 卡片网格 / 一屏紧凑全览双视图。
- **静态硬件配置清单**：按需一次性采集 CPU、主板与 BIOS、内存条明细、显卡、硬盘、显示器与网络信息，零后台轮询、无需内核驱动，支持一键复制配置单。

## 文档

* **[架构设计与长期维护手册](docs/ARCHITECTURE_AND_MAINTENANCE.md)**：完整记录软件分层架构、17 款工具更新源矩阵、零限流下载/解压/硬件采集技术细节，以及日常巡检、排障与发版维护 SOP。

## 本地开发

### 1. 前端热更新预览（任意平台，无需安装 GTK/WebKit）

```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
npm run dev
```

浏览器打开 `http://localhost:1420` 即可预览完整 UI 交互。

### 2. Fedora 上运行完整 Tauri 2 桌面窗口

安装 Tauri 2 所需的系统开发库（一次性）：

```bash
sudo dnf install -y webkit2gtk4.1-devel gtk3-devel libsoup3-devel librsvg2-devel openssl-devel pkg-config
```

随后启动桌面端开发模式：

```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
npm run tauri dev
```

### 3. 运行 Rust 核心单元测试

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cd src-tauri && cargo test -p kitbox-core
```

### 4. 编译 Windows 便携版 / 安装包

- **GitHub Actions（推荐）**：推送仓库后，`.github/workflows/build-windows.yml` 会自动产出 `KitBox-Windows-x64-Portable.zip`（单文件便携版）和 NSIS 安装包。
- **Windows 本地**：安装 Rust + Node.js 后执行 `npm install && npm run tauri build`。
