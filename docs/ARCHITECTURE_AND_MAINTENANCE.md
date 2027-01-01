# KitBox 架构设计与长期维护手册

> 适用版本：**v0.1.3**（首个长期稳定基线版本）  
> 目标定位：轻量、极简、启动器与工具完全解耦、支持单工具独立滚动更新的 Windows 个人硬件工具箱。

---

## 1. 设计理念与边界

KitBox 旨在解决传统“打包式工具箱”（如原版图吧工具箱及各类大而全的重构版）的两个核心痛点：

1. **拒绝臃肿**：不内置无关的推广脚本、冷门工具、格式转换或常驻后台服务，只保留高频刚需的 **17 款免费/绿色便携工具**，且全部按需下载，启动器单文件仅 **~6 MB**。
2. **启动器与工具彻底解耦**：启动器本身功能稳定后长期无需改版；所有子工具均通过上游 Manifest 驱动，支持**单独检查更新、单独滚动升级、版本锁定、本地导入**，升级自动保留个人配置。
3. **零后台负担**：首页仅提供**按需一次性采集的静态硬件配置清单**，不常驻内核驱动，不做后台传感器轮询。

---

## 2. 软件架构总览

### 2.1 分层架构

```mermaid
flowchart TB
    subgraph UI["前端界面层 (React 19 + TypeScript + Tailwind CSS v4)"]
        TitleBar["TitleBar (无边框标题栏 / 全局搜索 / 更新检查)"]
        Sidebar["Sidebar (Win11 NavigationView 分类导航)"]
        ToolsPage["ToolsPage (卡片网格 / 一屏紧凑双视图)"]
        HardwarePage["HardwarePage (静态硬件配置单 / 一键复制)"]
        SettingsPage["SettingsPage (目录 / 代理 / GitHub 镜像 / 图吧导入)"]
        Bridge["src/lib/api.ts (Tauri IPC 桥接 + 浏览器 Mock 预览)"]
    end

    subgraph Shell["桌面壳层 (src-tauri · Tauri 2)"]
        Commands["#[tauri::command] 命令路由"]
        Events["tool-progress 实时下载/解压进度事件"]
        Vibrancy["Win11 Mica / Win10 Acrylic 原生窗口材质"]
    end

    subgraph Core["纯 Rust 核心库 (crates/kitbox-core · 零 GTK/WebKit 依赖)"]
        Registry["registry.rs (17 款内置工具清单与元数据)"]
        State["state.rs (kitbox-state.json 状态持久化 & 可执行文件发现)"]
        Updater["updater.rs (零限流版本解析 / 流式下载 / SHA-256 / 解压 / 原子替换)"]
        Hardware["hardware.rs (Windows CIM/注册表 + Linux /proc /sys 硬件采集)"]
        Launcher["launcher.rs (UAC 提权启动 / 本地目录与图吧目录导入)"]
    end

    subgraph Upstream["上游滚动更新源"]
        Scoop["ScoopInstaller/Extras JSON (raw.githubusercontent.com)"]
        GitHub["GitHub Releases (302 重定向 + expanded_assets)"]
        Direct["官方稳定直链 (如 Maxon Cinebench R23)"]
    end

    UI --> Bridge
    Bridge <-->|"Tauri IPC / Event"| Shell
    Shell --> Core
    Updater --> Upstream
```

### 2.2 为什么拆分为 `kitbox-core` + `src-tauri`？

`src-tauri/Cargo.toml` 采用 Cargo Workspace 结构，将全部业务逻辑抽离到纯 Rust 库 `crates/kitbox-core` 中：

* **跨平台快速验证**：`kitbox-core` 不依赖任何 GUI / GTK / WebKit2GTK 系统库，在 Linux 开发机与 Windows CI 上均可秒级编译并运行 `cargo test -p kitbox-core` 和全源巡检工具 `cargo run -p kitbox-core --example check_all`。
* **职责边界清晰**：`src-tauri/src/lib.rs` 仅负责 Tauri 命令转发、进度事件推送与 Windows 窗口材质初始化，代码量极小且几乎不需要改动。

### 2.3 目录与数据持久化布局

#### 源码目录

```text
kitbox/
├── .github/workflows/build-windows.yml   # Windows x64 自动编译与 Release 发布
├── docs/ARCHITECTURE_AND_MAINTENANCE.md  # 本文档
├── src/                                  # React + TypeScript Fluent Design 2 前端
│   ├── styles/fluent.css                 # Win11 Mica 质感 / 浅深色 Design Tokens
│   ├── lib/api.ts                        # Tauri IPC 封装 + 浏览器预览降级
│   ├── lib/icons.tsx                     # 17 款工具统一风格 Fluent 矢量徽标
│   └── components/                       # TitleBar / Sidebar / ToolsPage / HardwarePage / SettingsPage / Modal
└── src-tauri/
    ├── tauri.conf.json                   # Tauri 2 窗口与 NSIS 打包配置
    ├── src/lib.rs                        # Tauri 2 IPC 入口与 Win11 Mica 材质
    └── crates/kitbox-core/
        ├── src/models.rs                 # 全量前后端共享数据结构
        ├── src/registry.rs               # 17 款内置工具清单（单一事实源）
        ├── src/state.rs                  # 状态读写、版本归一化、exe 探测
        ├── src/updater.rs                # 版本检查、流式下载、校验、解压、配置保留
        ├── src/hardware.rs               # Windows/Linux 静态硬件配置单采集与格式化
        ├── src/launcher.rs               # 提权启动、卸载、本地/图吧目录导入
        └── examples/check_all.rs         # 一键实网巡检 17 个上游更新源的 CLI 工具
```

#### Windows 运行时数据目录（绿色便携优先）

`state.rs::default_data_dir()` 在 Windows 上启动时会先测试 `KitBox.exe` 同级目录是否可写：

* **可写（推荐便携模式）**：数据存放于 `<KitBox.exe 同级>\KitBoxData\`
  * `KitBoxData\kitbox-state.json`：工具安装状态、版本号、收藏/锁定标记、代理与主题设置、远端版本缓存。
  * `KitBoxData\tools\<tool-id>\`：各工具独立目录，互不干扰。
  * `KitBoxData\tools\.cache\` / `.staging\`：下载缓存与原子替换暂存区。
* **不可写（如安装在 `Program Files`）**：自动回退到 `%LOCALAPPDATA%\kitbox\KitBox\data\`。

---

## 3. 内置工具清单与更新源矩阵（v0.1.3 · 共 17 款）

| 分类 | ID | 工具名称 | 上游更新源 | SHA-256 | 默认提权 | 升级保留配置 (`persist`) | 特殊说明 |
| :--- | :--- | :--- | :--- | :---: | :---: | :--- | :--- |
| CPU | `cpu-z` | CPU-Z | Scoop `cpu-z` | ✓ | 是 | `cpuz.ini` | — |
| CPU | `coretemp` | Core Temp | Scoop `coretemp` | ✓ | 是 | `CoreTemp.ini`, `languages`, `plugins` | — |
| CPU | `smudebugtool` | SMUDebugTool | GitHub `irusanov/SMUDebugTool` | ✓ | 是 | `SMUDebugTool.exe.config`, `SMUDebugTool.json` | 同 ZenTimings 作者 |
| CPU | `y-cruncher` | y-cruncher | GitHub `Mysticial/y-cruncher` | — | 是 | `Config` | 自动去壳顶层目录 |
| CPU | `cinebench-r23` | Cinebench R23 | Maxon 官方直链 (`23.200`) | — | 否 | `cb_ranking` | R23 已停更固定经典版 |
| 内存 | `tm5` | TestMem5 (TM5) | GitHub `CoolCmd/TestMem5` | — | 是 | `bin` | `.7z` 归档，保留自定义烤机 `.cfg` |
| 内存 | `zentimings` | ZenTimings | GitHub `irusanov/ZenTimings` | ✓ | 是 | `ZenTimings.exe.config` | 自动读取伴随 `.sha256` |
| 显卡 | `gpu-z` | GPU-Z | Scoop `gpu-z` | ✓ | 否 | — | 依赖 `Scoop/1.0` UA 直连 |
| 显卡 | `ddu` | DDU | Scoop `ddu` | ✓ | 是 | `settings` | 7z 自解压 `.exe`，自动扫描 7z 头解压 |
| 磁盘 | `crystaldiskinfo` | CrystalDiskInfo Shizuku | Scoop `crystaldiskinfo` + `Shizuku` 变体 | — | 是 | `Smart`, `DiskInfo.ini` | 自动映射 SourceForge 雫版（含语音） |
| 磁盘 | `crystaldiskmark` | CrystalDiskMark Shizuku | Scoop `crystaldiskmark` + `Shizuku` 变体 | — | 是 | `DiskMark*.ini` | 自动映射 SourceForge 雫版 |
| 磁盘 | `diskgenius` | DiskGenius | Scoop `diskgenius` | ✓ | 是 | `Options.ini` | 若用本地中文版可导入后锁定版本 |
| 综合 | `hwinfo` | HWiNFO64 | Scoop `hwinfo` | ✓ | 是 | `HWiNFO64.INI` | — |
| 综合 | `rtss` | RTSS | Scoop `rtss` | ✓ | 是 | `Profiles`, `Plugins/Client/Overlays`, `Plugins/Client`, `EncoderServer.cfg` | 嵌套 NSIS 便携解包（优先 7z，无 7z 回退静默安装） |
| 其他 | `geekuninstaller` | Geek Uninstaller | Scoop `geekuninstaller` | ✓ | 是 | — | `.7z` 归档 |
| 其他 | `rufus` | Rufus | Scoop `rufus` | ✓ | 是 | `Rufus`, `rufus.ini` | 单文件 `.exe` 直接重命名 |
| 其他 | `ventoy` | Ventoy | Scoop `ventoy` | ✓ | 是 | `log.txt`, `Ventoy2Disk.ini`, `ventoy.json` | 按 `extract_dir` 去壳 |

---

## 4. 核心技术细节与关键踩坑记录

### 4.1 零限流滚动更新引擎 (`updater.rs`)

1. **完全规避 GitHub REST API 限流**：
   * 未认证的 `api.github.com` 仅限 60 次/小时，极易在共享代理 IP 下报 `403 rate limit exceeded`。
   * **Scoop 源**：直接拉取 `raw.githubusercontent.com/ScoopInstaller/Extras/master/bucket/<slug>.json`，无 API 额度限制。
   * **GitHub Release 源**：禁止重定向请求 `https://github.com/<owner>/<repo>/releases/latest`，从 `302 Location` 提取最新 tag，再请求 `releases/expanded_assets/<tag>` 用正则匹配下载包与伴随 `.sha256` 文件，全程不走 REST API。
2. **`Scoop/1.0` User-Agent 的必要性**：
   * TechPowerUp 的静态下载节点（`us2-dl.techpowerup.com`）仅放行官方包管理器 UA（如 `Scoop/1.0` / `winget-cli`），普通/自定义 UA 会直接返回 `404`。
   * SourceForge 对浏览器 UA 会返回 HTML 倒计时页，对 `Scoop/1.0` 则直接 `302` 到二进制文件。
   * 因此 `build_http_client()` 统一使用 `Scoop/1.0 (+http://scoop.sh/) PowerShell/7.4 (Windows NT 10.0; Win64; x64; Desktop)`。
3. **大体积工具防超时**：
   * 使用 `connect_timeout(20s)` + `read_timeout(60s)`（单次分片读取超时），**不设全局请求总超时**，避免 CrystalDiskInfo Shizuku（~250 MB）或 Cinebench R23（~262 MB）在慢网下中途超时失败。
4. **GitHub 加速镜像边界**：
   * `apply_github_mirror()` 仅对 `https://github.com/` 和 `https://raw.githubusercontent.com/` 生效，不会错误拼接到 SourceForge、CPUID、TechPowerUp、Maxon 等第三方官网直链上。

### 4.2 多格式解压、配置保留与原子替换

* **纯 Rust 零依赖解压**：
  * 使用 `zip` + `sevenz-rust2`（基于 `rustls-tls`，不依赖系统 OpenSSL，也不强制要求用户预装 7-Zip）。
  * 对 DDU 这类 **7z 自解压 `.exe`**，`find_7z_header_offset()` 在文件前 4 MB 内定位 7z 魔数 `37 7A BC AF 27 1C`，剥离 PE 壳后直接用纯 Rust 解压。
* **RTSS 嵌套 NSIS 便携解包 (`unpack_rtss_nested_installer`)**：
  * Guru3D 官方包为 `.zip` 内嵌 `RTSSSetup*.exe`（NSIS-3 格式）。
  * 优先自动探测系统已安装的 `7z.exe`（`PATH`、`Program Files\7-Zip`、Scoop shims）执行 `7z x -tNsis -y` 绿色解包，清理 `$PLUGINSDIR` / `Redist` / `Uninstall*`，并将 `RTSSHooks.dll.copy` 与 `RTSSHooks64.dll.copy` 重命名为正式 DLL（零 UAC、零注册表）。
  * 若系统未安装 7-Zip，则自动回退到 Windows PowerShell 提权执行 `RTSSSetup*.exe /S /D=<staging_dir>` 静默解包。
* **不丢配置与安全回滚**：
  * 新版本先完整解压到 `tools/.staging/<id>`；
  * `preserve_persisted_files()` 将旧目录中声明的 `persist` 文件/目录合并进新目录（合并目录时跳过 `.exe`/`.dll`/`.sys`，避免旧二进制覆盖新版本）；
  * 旧目录重命名为 `.bak`，新目录原子移入目标位置；若目标程序正在运行导致替换失败，自动从 `.bak` 回滚并提示先关闭对应工具。

### 4.3 Windows 静态硬件配置清单 (`hardware.rs`)

* **中文系统防乱码**：PowerShell 子进程显式指定 `[Console]::OutputEncoding = [System.Text.Encoding]::UTF8` 与 `$OutputEncoding = UTF8`，配合 `CREATE_NO_WINDOW`（`0x0800_0000`）隐藏黑框。
* **内存条去 `Unknown` 增强**：
  * 解析 `Win32_PhysicalMemory.SMBIOSMemoryType` 识别 `DDR3`/`DDR4`/`DDR5`/`LPDDR4`/`LPDDR5`/`LPDDR5X`；
  * 内置常见 JEDEC 十六进制厂商码映射表（`802C` Micron、`80AD` SK Hynix、`80CE` Samsung、`04CD` G.Skill、`0198` Kingston、`04CB` ADATA、`059B` Crucial、`0761` 金百达等）；
  * 当 BIOS 未返回厂商时，根据 `PartNumber` 前缀二次推断品牌；过滤 `Unknown`/`0000`/`Undefined`/`To Be Filled By O.E.M.` 等占位符，最终兜底展示 `DDR5 内存` 等清晰描述。
* **>4 GB 独显显存修复**：`Win32_VideoController.AdapterRAM` 为 32 位无符号整数，超过 4 GB 会溢出；优先读取注册表 `HKLM:\SYSTEM\ControlSet001\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*\HardwareInformation.qwMemorySize`（64 位精确值）。
* **真实显示器型号**：优先读取 `root\wmi` 下的 `WmiMonitorID.UserFriendlyName` 解码真实面板/显示器名称。

---

## 5. 长期维护规则与操作手册（SOP）

### 5.1 日常使用与免维护原则

1. **只滚小工具，不折腾启动器**：正常情况下无需更新 `KitBox.exe` 本体，直接在顶栏点「检查更新」滚动升级单个或全部小工具即可。
2. **自定义/特定版本保护**：若某些工具你更喜欢本地汉化版或自备版本（例如 DiskGenius 特定版、自定义烤机配置的 TM5），用卡片菜单 `...` → **「从本地文件夹导入」** 并勾选 **「锁定版本」**，批量更新会自动跳过。
3. **升级前关闭目标工具**：Windows 会锁定运行中的 `.exe`/`.dll`，若某工具正在运行，更新时会安全回滚并提示关闭后再重试。
4. **整机迁移与备份**：直接打包拷贝 `KitBox.exe` 与同级 `KitBoxData/` 目录即可在任意新电脑上恢复全部工具、配置、收藏与版本锁定状态。
5. **杀软误报处理**：自编译未签名的 Tauri 程序以及底层 Ring0 硬件工具（ZenTimings、SMUDebugTool、HWiNFO、TM5）容易被 Windows Defender 拦截，建议直接把 `KitBox` 根目录加入 Defender 排除项。

### 5.2 定期上游源体检（建议每 2–3 个月或遇到更新失败时执行）

在开发机执行一键实网巡检脚本，并发验证全部 17 款工具的上游清单解析状态：

```bash
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd src-tauri
cargo run -p kitbox-core --example check_all
```

* 正常输出应为 `Summary: 17 succeeded, 0 failed.`。
* 同时可运行全部单元测试（含真实 Byte-Range 下载探测）：
  ```bash
  cargo test -p kitbox-core
  ```

### 5.3 上游源失效排查 SOP

| 故障现象 | 常见原因 | 排查与修复方式 |
| :--- | :--- | :--- |
| 某工具检查更新报 `HTTP 404` | Scoop Extras 中该软件 slug 改名或移除 | 打开 `https://github.com/ScoopInstaller/Extras/tree/master/bucket` 核对最新文件名并更新 `registry.rs` |
| 下载报 `403` / `404` 但官网浏览器能打开 | 上游增加了 UA 或 `Referer` 校验 | 先用 `curl -r 0-1023 -i` 对比不同 `User-Agent` / `Referer` 响应头，确认有效请求头后再调整 `updater.rs` |
| GitHub Release 匹配不到附件 | 上游作者更改了发行包文件名格式 | 访问 `https://github.com/<owner>/<repo>/releases/latest` 查看实际文件名，更新 `registry.rs` 中的 `asset_regex` |
| `SHA-256 校验失败` | 镜像劫持、下载损坏或上游静默替换了同版本文件 | 先关闭镜像/代理重试；若上游确实静默重打包，等 Scoop 自动更新哈希或手动核对 |
| 首页硬件信息出现新的十六进制厂商码 | 新的内存品牌未收录进 JEDEC 映射表 | 在 `hardware.rs` 的 `decode_jedec_vendor()` 或 `infer_vendor_from_part_number()` 中追加一行映射并补一条单测 |

### 5.4 新增 / 删除一款内置工具的标准 Checklist

若日后需要调整工具清单（原则上仅收录**免费、绿色便携、免安装**的工具），按以下 4 步修改即可：

1. **后端清单**：编辑 `src-tauri/crates/kitbox-core/src/registry.rs` 中的 `builtin_tools()`（填写 `id`、`executable_candidates`、`persist`、`update_source`）。
2. **图标与预览**：
   * 在 `src/lib/icons.tsx` 的 `PALETTE` 中添加专属配色与 2–4 字缩写；
   * 同步更新 `src/lib/api.ts` 的 `mockTools`（便于浏览器预览）与 `src/components/SettingsPage.tsx` 中的工具总数文案。
3. **测试验证**：
   * 更新 `src-tauri/crates/kitbox-core/src/lib.rs` 的工具数量与 ID 断言；
   * 运行 `npm run build`、`cargo test -p kitbox-core`、`cargo run -p kitbox-core --example check_all`、`cargo check` 确认全绿且 0 警告。
4. **移除旧工具的本地残留**：从 `registry.rs` 移除的工具会自动从界面消失，不会导致旧 `kitbox-state.json` 崩溃；本地旧文件夹 `KitBoxData/tools/<old-id>` 按需手动删除即可。

### 5.5 版本号同步与发版规范

* **仅修改文档（不改代码）**：在提交信息中加入 `[skip ci]`，避免触发无意义的 Windows 编译。
* **正式发布新版本**：
  1. 同步更新以下 4 处版本号：
     * `package.json` → `"version"`
     * `src-tauri/Cargo.toml` → `version`
     * `src-tauri/tauri.conf.json` → `"version"`
     * `src/components/SettingsPage.tsx` → 关于栏版本号
  2. 提交并推送 `main`，然后打语义化标签推送触发自动发布：
     ```bash
     git tag v0.1.x
     git push origin v0.1.x
     ```
  3. GitHub Actions（`.github/workflows/build-windows.yml`）会在 `windows-latest` 上自动运行单元测试、编译 Release（启用 LTO + `opt-level = "s"` + `strip`），约 3–5 分钟后自动发布到 Releases，包含：
     * `KitBox.exe`（单文件便携版，覆盖原文件即可无损升级）
     * `KitBox-Windows-x64-Portable.zip`
     * `KitBox_<ver>_x64-setup.exe`（NSIS 安装版）

---

## 6. 本地开发环境备忘（Fedora Linux）

* **用户态工具链路径**：
  * Node.js：`~/.local/bin/node`（指向 `~/.local/node/bin/`）
  * Rust / Cargo：`~/.cargo/bin/`
  * 终端开发前确保 `export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"`
* **常用开发命令**：
  * 前端热更新预览：`npm run dev`（浏览器访问 `http://localhost:1420`）
  * 原生 Tauri 2 桌面调试：`npm run tauri dev`（注意先关闭单独运行的 `npm run dev` 避免 `1420` 端口冲突）
  * 生产构建检查：`npm run build && (cd src-tauri && cargo test -p kitbox-core && cargo check)`
