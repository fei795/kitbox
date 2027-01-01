use kitbox_core::hardware::{collect_hardware_snapshot, format_hardware_text};
use kitbox_core::launcher::{
    import_from_tuba_directory, import_local_tool_folder, launch_tool as core_launch_tool,
    open_directory, uninstall_tool as core_uninstall_tool,
};
use kitbox_core::models::{
    AppSettings, CustomToolInput, DownloadProgress, HardwareSnapshot, ToolView,
};
use kitbox_core::state::StateStore;
use kitbox_core::updater::{install_or_update_tool as core_install, resolve_remote_release};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
#[cfg(target_os = "windows")]
use tauri::Manager;
use tauri::{AppHandle, Emitter, State};

struct AppState {
    store: Mutex<StateStore>,
    check_errors: Mutex<HashMap<String, String>>,
}

impl AppState {
    fn snapshot_views(&self) -> Result<Vec<ToolView>, String> {
        let mut store = self.store.lock().map_err(|e| e.to_string())?;
        store.refresh_installed_presence();
        let errs = self.check_errors.lock().map_err(|e| e.to_string())?;
        Ok(store.build_tool_views(&errs))
    }
}

#[tauri::command]
fn get_tools(state: State<'_, AppState>) -> Result<Vec<ToolView>, String> {
    state.snapshot_views()
}

#[tauri::command]
async fn check_updates(
    state: State<'_, AppState>,
    tool_id: Option<String>,
) -> Result<Vec<ToolView>, String> {
    let (targets, settings) = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let defs = match &tool_id {
            Some(id) => store.find_definition(id).into_iter().collect(),
            None => store.all_definitions(),
        };
        (defs, store.settings().clone())
    };

    let mut handles = Vec::with_capacity(targets.len());
    for def in targets {
        let cfg = settings.clone();
        handles.push(tokio::spawn(async move {
            let id = def.id.clone();
            let res = resolve_remote_release(&def, &cfg).await;
            (id, res)
        }));
    }

    let mut resolved = Vec::new();
    for handle in handles {
        if let Ok(item) = handle.await {
            resolved.push(item);
        }
    }

    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        let mut errs = state.check_errors.lock().map_err(|e| e.to_string())?;
        for (id, outcome) in resolved {
            match outcome {
                Ok(Some(info)) => {
                    errs.remove(&id);
                    let _ = store.set_cached_remote(&id, info);
                }
                Ok(None) => {
                    errs.remove(&id);
                }
                Err(e) => {
                    errs.insert(id, e.to_string());
                }
            }
        }
    }

    state.snapshot_views()
}

#[tauri::command]
async fn install_or_update_tool(
    app: AppHandle,
    state: State<'_, AppState>,
    tool_id: String,
) -> Result<Vec<ToolView>, String> {
    let (def, cached_release, prev_state, tools_dir, settings) = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let def = store
            .find_definition(&tool_id)
            .ok_or_else(|| format!("未找到工具: {tool_id}"))?;
        (
            def,
            store.get_cached_remote(&tool_id),
            store.tool_state(&tool_id),
            store.tools_dir(),
            store.settings().clone(),
        )
    };

    let emit_progress = |p: DownloadProgress| {
        let _ = app.emit("tool-progress", &p);
    };

    emit_progress(DownloadProgress {
        tool_id: tool_id.clone(),
        stage: "resolving".into(),
        downloaded_bytes: 0,
        total_bytes: None,
        percent: None,
        message: format!("正在获取 {} 最新版本信息...", def.name),
    });

    // Always try fresh resolve first, fall back to cached release if available
    let release = match resolve_remote_release(&def, &settings).await {
        Ok(Some(r)) => r,
        Ok(None) => return Err("该工具为本地手动工具，无远端更新源".into()),
        Err(err) => {
            if let Some(cached) = cached_release {
                cached
            } else {
                emit_progress(DownloadProgress {
                    tool_id: tool_id.clone(),
                    stage: "error".into(),
                    downloaded_bytes: 0,
                    total_bytes: None,
                    percent: None,
                    message: err.to_string(),
                });
                return Err(err.to_string());
            }
        }
    };

    let res = core_install(&def, &release, &tools_dir, &settings, emit_progress).await;
    match res {
        Ok(mut new_state) => {
            new_state.favorite = prev_state.favorite;
            new_state.locked = prev_state.locked;
            let mut store = state.store.lock().map_err(|e| e.to_string())?;
            store
                .set_cached_remote(&tool_id, release)
                .map_err(|e| e.to_string())?;
            store
                .set_tool_state(&tool_id, new_state)
                .map_err(|e| e.to_string())?;
            let mut errs = state.check_errors.lock().map_err(|e| e.to_string())?;
            errs.remove(&tool_id);
        }
        Err(err) => {
            emit_progress(DownloadProgress {
                tool_id,
                stage: "error".into(),
                downloaded_bytes: 0,
                total_bytes: None,
                percent: None,
                message: err.to_string(),
            });
            return Err(err.to_string());
        }
    }

    state.snapshot_views()
}

#[tauri::command]
fn launch_tool(
    state: State<'_, AppState>,
    tool_id: String,
    as_admin: Option<bool>,
) -> Result<String, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let def = store
        .find_definition(&tool_id)
        .ok_or_else(|| format!("未找到工具: {tool_id}"))?;
    let runtime = store.tool_state(&tool_id);
    let exe = runtime
        .executable_path
        .ok_or_else(|| format!("{} 尚未下载，请先点击下载", def.name))?;
    let elevate = as_admin.unwrap_or(def.default_admin);
    core_launch_tool(&PathBuf::from(exe), elevate).map_err(|e| e.to_string())
}

#[tauri::command]
fn uninstall_tool(state: State<'_, AppState>, tool_id: String) -> Result<Vec<ToolView>, String> {
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        core_uninstall_tool(&mut store, &tool_id).map_err(|e| e.to_string())?;
    }
    state.snapshot_views()
}

#[tauri::command]
fn open_tool_folder(state: State<'_, AppState>, tool_id: String) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let runtime = store.tool_state(&tool_id);
    let dir = runtime
        .install_dir
        .map(PathBuf::from)
        .unwrap_or_else(|| store.tools_dir());
    open_directory(&dir).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_tools_root(state: State<'_, AppState>) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    open_directory(&store.tools_dir()).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_tool_lock(state: State<'_, AppState>, tool_id: String) -> Result<Vec<ToolView>, String> {
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store.toggle_lock(&tool_id).map_err(|e| e.to_string())?;
    }
    state.snapshot_views()
}

#[tauri::command]
fn toggle_tool_favorite(
    state: State<'_, AppState>,
    tool_id: String,
) -> Result<Vec<ToolView>, String> {
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store.toggle_favorite(&tool_id).map_err(|e| e.to_string())?;
    }
    state.snapshot_views()
}

#[tauri::command]
fn add_custom_tool(
    state: State<'_, AppState>,
    input: CustomToolInput,
) -> Result<Vec<ToolView>, String> {
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store.add_custom_tool(input).map_err(|e| e.to_string())?;
    }
    state.snapshot_views()
}

#[tauri::command]
fn remove_custom_tool(state: State<'_, AppState>, tool_id: String) -> Result<Vec<ToolView>, String> {
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .remove_custom_tool(&tool_id)
            .map_err(|e| e.to_string())?;
    }
    state.snapshot_views()
}

#[tauri::command]
fn import_tool_folder(
    state: State<'_, AppState>,
    tool_id: String,
    source_dir: String,
    lock_version: bool,
) -> Result<Vec<ToolView>, String> {
    {
        let mut store = state.store.lock().map_err(|e| e.to_string())?;
        import_local_tool_folder(&mut store, &tool_id, &PathBuf::from(source_dir), lock_version)
            .map_err(|e| e.to_string())?;
    }
    state.snapshot_views()
}

#[tauri::command]
fn import_tuba_folder(
    state: State<'_, AppState>,
    tuba_root: String,
    lock_imported: bool,
) -> Result<Vec<String>, String> {
    let mut store = state.store.lock().map_err(|e| e.to_string())?;
    import_from_tuba_directory(&mut store, &PathBuf::from(tuba_root), lock_imported)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_hardware_snapshot() -> Result<HardwareSnapshot, String> {
    tokio::task::spawn_blocking(collect_hardware_snapshot)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn format_hardware_spec(snapshot: HardwareSnapshot) -> String {
    format_hardware_text(&snapshot)
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    Ok(store.settings().clone())
}

#[tauri::command]
fn save_settings(state: State<'_, AppState>, settings: AppSettings) -> Result<AppSettings, String> {
    let mut store = state.store.lock().map_err(|e| e.to_string())?;
    store.update_settings(settings).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = StateStore::load_default().expect("failed to initialize KitBox state store");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            store: Mutex::new(store),
            check_errors: Mutex::new(HashMap::new()),
        })
        .setup(|app| {
            #[cfg(target_os = "windows")]
            if let Some(window) = app.get_webview_window("main") {
                if window_vibrancy::apply_mica(&window, None).is_err() {
                    let _ = window_vibrancy::apply_acrylic(&window, Some((243, 243, 243, 200)));
                }
            }
            let _ = app;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_tools,
            check_updates,
            install_or_update_tool,
            launch_tool,
            uninstall_tool,
            open_tool_folder,
            open_tools_root,
            toggle_tool_lock,
            toggle_tool_favorite,
            add_custom_tool,
            remove_custom_tool,
            import_tool_folder,
            import_tuba_folder,
            get_hardware_snapshot,
            format_hardware_spec,
            get_settings,
            save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running KitBox");
}
