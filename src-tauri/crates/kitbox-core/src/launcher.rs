use crate::models::ToolRuntimeState;
use crate::registry::tuba_archive_subpath;
use crate::state::{find_executable, StateStore};
use anyhow::{anyhow, bail, Context, Result};
use std::fs;
use std::path::Path;
use std::process::Command;
use walkdir::WalkDir;

/// Launches a tool executable (supports Windows UAC elevation with `runas`).
pub fn launch_tool(exe_path: &Path, as_admin: bool) -> Result<String> {
    if !exe_path.exists() {
        bail!("找不到可执行文件: {}", exe_path.display());
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let work_dir = exe_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_string_lossy()
            .replace('\'', "''");
        let file = exe_path.to_string_lossy().replace('\'', "''");

        if as_admin {
            let cmd = format!(
                "Start-Process -FilePath '{file}' -WorkingDirectory '{work_dir}' -Verb RunAs"
            );
            let status = Command::new("powershell")
                .args(["-NoProfile", "-NonInteractive", "-Command", &cmd])
                .creation_flags(CREATE_NO_WINDOW)
                .status()
                .context("以管理员权限启动失败")?;
            if !status.success() {
                bail!("用户取消了 UAC 提权或启动失败");
            }
        } else {
            Command::new(exe_path)
                .current_dir(exe_path.parent().unwrap_or_else(|| Path::new(".")))
                .spawn()
                .with_context(|| format!("启动 {} 失败", exe_path.display()))?;
        }
        return Ok(format!("已启动 {}", exe_path.display()));
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = as_admin;
        Ok(format!(
            "Linux 预览模式：在 Windows 上将{}启动 {}",
            if as_admin { "以管理员权限" } else { "" },
            exe_path.display()
        ))
    }
}

pub fn open_directory(dir: &Path) -> Result<()> {
    if !dir.exists() {
        fs::create_dir_all(dir)?;
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe").arg(dir).spawn()?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open").arg(dir).spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(dir).spawn()?;
    }
    Ok(())
}

pub fn uninstall_tool(store: &mut StateStore, tool_id: &str) -> Result<()> {
    let state = store.tool_state(tool_id);
    let tools_root = store.tools_dir();
    let managed_dir = tools_root.join(tool_id);

    if let Some(dir_str) = state.install_dir {
        let dir = Path::new(&dir_str);
        // Only delete directories managed inside tools_dir so we never delete arbitrary user folders
        if dir.starts_with(&tools_root) && dir.exists() {
            fs::remove_dir_all(dir)
                .with_context(|| format!("删除目录失败，请先关闭相关程序: {}", dir.display()))?;
        }
    } else if managed_dir.exists() {
        fs::remove_dir_all(&managed_dir)?;
    }

    store.set_tool_state(
        tool_id,
        ToolRuntimeState {
            installed: false,
            installed_version: None,
            install_dir: None,
            executable_path: None,
            locked: state.locked,
            favorite: state.favorite,
            last_updated_at: None,
            source_note: None,
        },
    )
}

/// Imports a single local folder (e.g. user's customized AIDA64 / DiskGenius / TM5) into `<tools_dir>/<tool_id>`
/// and optionally locks its version so "Update All" won't overwrite it.
pub fn import_local_tool_folder(
    store: &mut StateStore,
    tool_id: &str,
    source_dir: &Path,
    lock_version: bool,
) -> Result<ToolRuntimeState> {
    let def = store
        .find_definition(tool_id)
        .ok_or_else(|| anyhow!("未找到工具定义: {tool_id}"))?;
    if !source_dir.is_dir() {
        bail!("所选路径不是有效文件夹: {}", source_dir.display());
    }

    let dest_dir = store.tools_dir().join(tool_id);
    if dest_dir.exists() {
        fs::remove_dir_all(&dest_dir)?;
    }
    fs::create_dir_all(&dest_dir)?;
    copy_dir_all(source_dir, &dest_dir)?;

    let exe = find_executable(&dest_dir, &def.executable_candidates)
        .ok_or_else(|| anyhow!("文件夹中未找到可启动的 {} 主程序", def.name))?;

    let prev = store.tool_state(tool_id);
    let new_state = ToolRuntimeState {
        installed: true,
        installed_version: Some("本地导入".into()),
        install_dir: Some(dest_dir.to_string_lossy().to_string()),
        executable_path: Some(exe.to_string_lossy().to_string()),
        locked: lock_version,
        favorite: prev.favorite,
        last_updated_at: Some(chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()),
        source_note: Some("本地文件夹导入".into()),
    };
    store.set_tool_state(tool_id, new_state.clone())?;
    Ok(new_state)
}

/// Scans an extracted 图吧工具箱 root folder and seeds any of the 14 curated tools found inside.
pub fn import_from_tuba_directory(
    store: &mut StateStore,
    tuba_root: &Path,
    lock_imported: bool,
) -> Result<Vec<String>> {
    if !tuba_root.is_dir() {
        bail!("请选择已解压的图吧工具箱根目录");
    }
    let mut imported = Vec::new();
    for def in store.all_definitions() {
        let Some(sub) = tuba_archive_subpath(&def.id) else {
            continue;
        };
        let candidate = tuba_root.join(sub);
        if candidate.is_dir() {
            if import_local_tool_folder(store, &def.id, &candidate, lock_imported).is_ok() {
                imported.push(def.name);
            }
        }
    }
    Ok(imported)
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<()> {
    for entry in WalkDir::new(src).into_iter().flatten() {
        let rel = entry.path().strip_prefix(src)?;
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
