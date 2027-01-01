use crate::models::{
    AppSettings, CustomToolInput, PersistedStore, RemoteReleaseInfo, ToolDefinition,
    ToolRuntimeState, ToolView, UpdateSource,
};
use crate::registry::builtin_tools;
use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct StateStore {
    state_file: PathBuf,
    data: PersistedStore,
}

impl StateStore {
    pub fn load_default() -> Result<Self> {
        let base_dir = default_data_dir();
        fs::create_dir_all(&base_dir)
            .with_context(|| format!("failed to create data dir {}", base_dir.display()))?;
        let state_file = base_dir.join("kitbox-state.json");
        Self::load_from_file(state_file, base_dir.join("tools"))
    }

    pub fn load_from_file(state_file: PathBuf, default_tools_dir: PathBuf) -> Result<Self> {
        let data = if state_file.exists() {
            let raw = fs::read_to_string(&state_file)
                .with_context(|| format!("failed to read {}", state_file.display()))?;
            serde_json::from_str::<PersistedStore>(&raw).unwrap_or_else(|_| {
                default_persisted_store(default_tools_dir.to_string_lossy().to_string())
            })
        } else {
            default_persisted_store(default_tools_dir.to_string_lossy().to_string())
        };

        let mut store = Self { state_file, data };
        store.refresh_installed_presence();
        let _ = store.save();
        Ok(store)
    }

    pub fn save(&self) -> Result<()> {
        if let Some(parent) = self.state_file.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.data)?;
        let tmp = self.state_file.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &self.state_file)?;
        Ok(())
    }

    pub fn settings(&self) -> &AppSettings {
        &self.data.settings
    }

    pub fn update_settings(&mut self, settings: AppSettings) -> Result<AppSettings> {
        self.data.settings = settings.clone();
        self.refresh_installed_presence();
        self.save()?;
        Ok(settings)
    }

    pub fn tools_dir(&self) -> PathBuf {
        PathBuf::from(&self.data.settings.tools_dir)
    }

    pub fn all_definitions(&self) -> Vec<ToolDefinition> {
        let mut all = builtin_tools();
        all.extend(self.data.custom_tools.clone());
        all
    }

    pub fn find_definition(&self, tool_id: &str) -> Option<ToolDefinition> {
        self.all_definitions().into_iter().find(|t| t.id == tool_id)
    }

    pub fn tool_state(&self, tool_id: &str) -> ToolRuntimeState {
        self.data
            .tool_states
            .get(tool_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn set_tool_state(&mut self, tool_id: &str, state: ToolRuntimeState) -> Result<()> {
        self.data.tool_states.insert(tool_id.to_string(), state);
        self.save()
    }

    pub fn set_cached_remote(&mut self, tool_id: &str, remote: RemoteReleaseInfo) -> Result<()> {
        self.data.cached_remote.insert(tool_id.to_string(), remote);
        self.save()
    }

    pub fn get_cached_remote(&self, tool_id: &str) -> Option<RemoteReleaseInfo> {
        self.data.cached_remote.get(tool_id).cloned()
    }

    pub fn toggle_lock(&mut self, tool_id: &str) -> Result<bool> {
        let entry = self
            .data
            .tool_states
            .entry(tool_id.to_string())
            .or_default();
        entry.locked = !entry.locked;
        let locked = entry.locked;
        self.save()?;
        Ok(locked)
    }

    pub fn toggle_favorite(&mut self, tool_id: &str) -> Result<bool> {
        let entry = self
            .data
            .tool_states
            .entry(tool_id.to_string())
            .or_default();
        entry.favorite = !entry.favorite;
        let fav = entry.favorite;
        self.save()?;
        Ok(fav)
    }

    pub fn add_custom_tool(&mut self, input: CustomToolInput) -> Result<ToolDefinition> {
        let exe_path = PathBuf::from(&input.executable_path);
        let install_dir = exe_path
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let exe_name = exe_path
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_else(|| input.executable_path.clone());

        let slug: String = input
            .name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let id = format!(
            "custom-{}-{}",
            slug.trim_matches('-'),
            chrono::Utc::now().timestamp() % 100_000
        );

        let def = ToolDefinition {
            id: id.clone(),
            name: input.name,
            subtitle: input.subtitle,
            category: input.category,
            homepage: String::new(),
            executable_candidates: vec![exe_name],
            default_admin: input.default_admin,
            persist: vec![],
            update_source: UpdateSource::Manual,
            is_custom: true,
        };

        self.data.custom_tools.push(def.clone());
        self.data.tool_states.insert(
            id,
            ToolRuntimeState {
                installed: exe_path.exists(),
                installed_version: Some("本地工具".into()),
                install_dir: Some(install_dir),
                executable_path: Some(input.executable_path),
                locked: true,
                favorite: false,
                last_updated_at: Some(chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()),
                source_note: Some("手动添加".into()),
            },
        );
        self.save()?;
        Ok(def)
    }

    pub fn remove_custom_tool(&mut self, tool_id: &str) -> Result<bool> {
        let before = self.data.custom_tools.len();
        self.data.custom_tools.retain(|t| t.id != tool_id);
        let removed = self.data.custom_tools.len() < before;
        if removed {
            self.data.tool_states.remove(tool_id);
            self.data.cached_remote.remove(tool_id);
            self.save()?;
        }
        Ok(removed)
    }

    /// Re-verify whether recorded tool executables still exist on disk,
    /// and auto-discover tools placed manually into `<tools_dir>/<tool_id>`.
    pub fn refresh_installed_presence(&mut self) {
        let tools_root = self.tools_dir();
        for def in self.all_definitions() {
            let entry = self.data.tool_states.entry(def.id.clone()).or_default();

            if let Some(ref exe) = entry.executable_path {
                if Path::new(exe).exists() {
                    entry.installed = true;
                    continue;
                }
            }

            let candidate_dir = entry
                .install_dir
                .as_ref()
                .map(PathBuf::from)
                .unwrap_or_else(|| tools_root.join(&def.id));

            if let Some(found) = find_executable(&candidate_dir, &def.executable_candidates) {
                entry.installed = true;
                entry.install_dir = Some(candidate_dir.to_string_lossy().to_string());
                entry.executable_path = Some(found.to_string_lossy().to_string());
                if entry.installed_version.is_none() {
                    entry.installed_version = Some("本地已有".into());
                }
            } else {
                entry.installed = false;
                entry.executable_path = None;
            }
        }
    }

    pub fn build_tool_views(&self, check_errors: &HashMap<String, String>) -> Vec<ToolView> {
        self.all_definitions()
            .into_iter()
            .map(|def| {
                let state = self.tool_state(&def.id);
                let remote = self.data.cached_remote.get(&def.id);
                let remote_version = remote.map(|r| r.version.clone());
                let update_available = match (&state.installed_version, &remote_version) {
                    (Some(local), Some(rem)) if state.installed && !state.locked => {
                        normalize_version(local) != normalize_version(rem)
                    }
                    _ => false,
                };
                let source_label = def.update_source.display_label();
                ToolView {
                    check_error: check_errors.get(&def.id).cloned(),
                    definition: def,
                    state,
                    remote_version,
                    update_available,
                    source_label,
                }
            })
            .collect()
    }
}

pub fn normalize_version(v: &str) -> String {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .replace('_', ".")
        .to_lowercase()
}

/// Case-insensitive search for any candidate executable inside `dir` (up to depth 3).
pub fn find_executable(dir: &Path, candidates: &[String]) -> Option<PathBuf> {
    if !dir.exists() {
        return None;
    }

    // 1. Direct relative match (fast path)
    for cand in candidates {
        let direct = dir.join(cand.replace('\\', "/"));
        if direct.is_file() {
            return Some(direct);
        }
    }

    // 2. Case-insensitive search across directory tree (depth <= 3)
    let lower_names: Vec<String> = candidates
        .iter()
        .filter_map(|c| {
            Path::new(&c.replace('\\', "/"))
                .file_name()
                .map(|f| f.to_string_lossy().to_lowercase())
        })
        .collect();

    let mut fallback_exe: Option<PathBuf> = None;
    for entry in WalkDir::new(dir).max_depth(3).into_iter().flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let fname = entry.file_name().to_string_lossy().to_lowercase();
        if lower_names.iter().any(|target| target == &fname) {
            return Some(entry.into_path());
        }
        if fallback_exe.is_none() && fname.ends_with(".exe") && !fname.contains("unins") {
            fallback_exe = Some(entry.into_path());
        }
    }

    fallback_exe
}

fn default_persisted_store(tools_dir: String) -> PersistedStore {
    PersistedStore {
        settings: AppSettings {
            tools_dir,
            proxy_url: None,
            github_mirror: None,
            theme: "system".into(),
            view_mode: "grid".into(),
            check_updates_on_startup: true,
        },
        tool_states: HashMap::new(),
        custom_tools: Vec::new(),
        cached_remote: HashMap::new(),
    }
}

/// Prefer portable directory beside the executable if writable (classic Windows toolbox behavior),
/// otherwise fall back to standard per-user app data directory.
pub fn default_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let probe = dir.join(".kitbox_write_probe");
                if fs::write(&probe, b"ok").is_ok() {
                    let _ = fs::remove_file(&probe);
                    return dir.join("KitBoxData");
                }
            }
        }
    }

    if let Some(proj) = ProjectDirs::from("io", "kitbox", "KitBox") {
        proj.data_local_dir().to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("KitBoxData")
    }
}
