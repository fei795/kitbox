pub mod hardware;
pub mod launcher;
pub mod models;
pub mod registry;
pub mod state;
pub mod updater;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AppSettings, UpdateSource};
    use crate::registry::builtin_tools;
    use crate::state::normalize_version;
    use crate::updater::{apply_github_mirror, find_7z_header_offset, parse_scoop_manifest};
    use serde_json::json;
    use std::fs;

    #[test]
    fn builtin_registry_has_all_14_curated_tools() {
        let tools = builtin_tools();
        assert_eq!(tools.len(), 14);
        let ids: Vec<&str> = tools.iter().map(|t| t.id.as_str()).collect();
        for expected in [
            "cpu-z",
            "coretemp",
            "tm5",
            "zentimings",
            "gpu-z",
            "ddu",
            "crystaldiskinfo",
            "crystaldiskmark",
            "diskgenius",
            "aida64",
            "hwinfo",
            "geekuninstaller",
            "rufus",
            "ventoy",
        ] {
            assert!(ids.contains(&expected), "missing tool: {expected}");
        }
    }

    #[test]
    fn scoop_manifest_handles_fragments_and_sourceforge() {
        let ddu = json!({
            "version": "18.1.6.4",
            "url": "https://download.wagnardsoft.com/DDU/DDU%20v18.1.6.4.exe#/dl.7z",
            "hash": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "extract_dir": "DDU v18.1.6.4"
        });
        let info = parse_scoop_manifest(&ddu).unwrap();
        assert_eq!(info.version, "18.1.6.4");
        assert_eq!(info.force_archive_ext.as_deref(), Some("7z"));
        assert_eq!(info.extract_dir.as_deref(), Some("DDU v18.1.6.4"));

        let cdi = json!({
            "version": "9.9.6",
            "url": "https://sourceforge.net/projects/crystaldiskinfo/files/9.9.6/CrystalDiskInfo9_9_6.zip",
            "persist": ["Smart", "DiskInfo.ini"]
        });
        let cdi_info = parse_scoop_manifest(&cdi).unwrap();
        assert!(cdi_info.download_url.ends_with("/download"));
        assert_eq!(cdi_info.extra_persist, vec!["Smart", "DiskInfo.ini"]);
    }

    #[test]
    fn github_mirror_applies_only_to_github_hosts() {
        let gh = "https://raw.githubusercontent.com/ScoopInstaller/Extras/master/bucket/cpu-z.json";
        assert_eq!(
            apply_github_mirror(gh, Some("https://ghfast.top")),
            format!("https://ghfast.top/{gh}")
        );
        let cpuid = "https://download.cpuid.com/cpu-z/cpu-z_3.02.1-en.zip";
        assert_eq!(apply_github_mirror(cpuid, Some("https://ghfast.top")), cpuid);
    }

    #[test]
    fn version_normalization_strips_v_prefix() {
        assert_eq!(normalize_version("v0.13.1"), normalize_version("0.13.1"));
        assert_eq!(normalize_version("V1.1.19"), normalize_version("1.1.19"));
    }

    #[test]
    fn sevenz_sfx_header_scan_finds_embedded_offset() {
        let tmp = std::env::temp_dir().join("kitbox_test_sfx.bin");
        let mut data = vec![0x90u8; 2048];
        data.extend_from_slice(b"7z\xbc\xaf\x27\x1c\x00\x04");
        fs::write(&tmp, &data).unwrap();
        let off = find_7z_header_offset(&tmp).unwrap();
        let _ = fs::remove_file(&tmp);
        assert_eq!(off, Some(2048));
    }

    #[test]
    fn hardware_snapshot_collects_cleanly() {
        let snap = hardware::collect_hardware_snapshot().unwrap();
        assert!(!snap.os.name.is_empty());
        assert!(!snap.cpu.name.is_empty());
        let txt = hardware::format_hardware_text(&snap);
        assert!(txt.contains("处理器"));
    }

    #[tokio::test]
    async fn live_update_check_smoke_cpu_z_and_tm5() {
        let settings = AppSettings {
            tools_dir: String::new(),
            proxy_url: None,
            github_mirror: None,
            theme: "system".into(),
            view_mode: "grid".into(),
            check_updates_on_startup: true,
        };
        let tools = builtin_tools();
        let cpuz = tools.iter().find(|t| t.id == "cpu-z").unwrap();
        let tm5 = tools.iter().find(|t| t.id == "tm5").unwrap();
        assert!(matches!(cpuz.update_source, UpdateSource::ScoopExtras { .. }));
        assert!(matches!(tm5.update_source, UpdateSource::GitHubRelease { .. }));

        let r1 = updater::resolve_remote_release(cpuz, &settings).await.unwrap().unwrap();
        assert!(!r1.version.is_empty());
        let r2 = updater::resolve_remote_release(tm5, &settings).await.unwrap().unwrap();
        assert!(!r2.version.is_empty());
        assert!(r2.download_url.contains("TestMem5"));
    }
}
