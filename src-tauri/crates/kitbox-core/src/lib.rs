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
    fn builtin_registry_has_all_curated_tools() {
        let tools = builtin_tools();
        assert_eq!(tools.len(), 17);
        let ids: Vec<&str> = tools.iter().map(|t| t.id.as_str()).collect();
        for expected in [
            "cpu-z",
            "coretemp",
            "smudebugtool",
            "y-cruncher",
            "cinebench-r23",
            "tm5",
            "zentimings",
            "gpu-z",
            "ddu",
            "crystaldiskinfo",
            "crystaldiskmark",
            "diskgenius",
            "hwinfo",
            "rtss",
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

    #[test]
    fn memory_normalization_cleans_unknown_and_decodes_jedec() {
        use crate::hardware::{decode_smbios_memory_type, normalize_memory_module};
        use crate::models::MemoryModule;

        assert_eq!(decode_smbios_memory_type(34), "DDR5");
        assert_eq!(decode_smbios_memory_type(26), "DDR4");

        // Unknown manufacturer with recognizable PartNumber -> infer brand
        let m1 = normalize_memory_module(MemoryModule {
            slot: "DIMM_A2".into(),
            manufacturer: "Unknown".into(),
            capacity_gb: 16.0,
            speed_mhz: Some(6000),
            memory_type: "DDR5".into(),
            part_number: "F5-6000J3038F16G".into(),
        });
        assert_eq!(m1.manufacturer, "G.Skill");

        // JEDEC hex vendor code -> decode brand
        let m2 = normalize_memory_module(MemoryModule {
            slot: "DIMM_B2".into(),
            manufacturer: "80AD".into(),
            capacity_gb: 16.0,
            speed_mhz: Some(5600),
            memory_type: "DDR5".into(),
            part_number: "Unknown".into(),
        });
        assert_eq!(m2.manufacturer, "SK Hynix");
        assert!(m2.part_number.is_empty());

        // Totally unknown BIOS strings -> clean DDR type fallback, never "Unknown"
        let m3 = normalize_memory_module(MemoryModule {
            slot: "Slot 1".into(),
            manufacturer: "Unknown".into(),
            capacity_gb: 16.0,
            speed_mhz: Some(4800),
            memory_type: "LPDDR5".into(),
            part_number: "0000".into(),
        });
        assert_eq!(m3.manufacturer, "LPDDR5 内存");
        assert!(m3.part_number.is_empty());
    }

    #[test]
    fn shizuku_variant_suffix_rewrites_sourceforge_url() {
        let cdi = json!({
            "version": "9.9.6",
            "url": "https://sourceforge.net/projects/crystaldiskinfo/files/9.9.6/CrystalDiskInfo9_9_6.zip",
            "hash": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        });
        let mut info = parse_scoop_manifest(&cdi).unwrap();
        updater::apply_variant_suffix(&mut info, "Shizuku");
        assert_eq!(info.version, "9.9.6-Shizuku");
        assert!(info.download_url.ends_with("CrystalDiskInfo9_9_6Shizuku.zip/download"));
        assert!(info.sha256.is_none());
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
        let gpuz = tools.iter().find(|t| t.id == "gpu-z").unwrap();
        assert!(matches!(cpuz.update_source, UpdateSource::ScoopExtras { .. }));
        assert!(matches!(tm5.update_source, UpdateSource::GitHubRelease { .. }));
        assert!(matches!(gpuz.update_source, UpdateSource::ScoopExtras { .. }));

        let r1 = updater::resolve_remote_release(cpuz, &settings).await.unwrap().unwrap();
        assert!(!r1.version.is_empty());
        let r2 = updater::resolve_remote_release(tm5, &settings).await.unwrap().unwrap();
        assert!(!r2.version.is_empty());
        assert!(r2.download_url.contains("TestMem5"));
        let r3 = updater::resolve_remote_release(gpuz, &settings).await.unwrap().unwrap();
        assert!(!r3.version.is_empty());
        // Verify GPU-Z download URL actually returns 200/206 with Scoop/1.0 UA (not 404!)
        let client = updater::build_http_client(&settings, true).unwrap();
        let resp = client.get(&r3.download_url).header("Range", "bytes=0-1023").send().await.unwrap();
        assert!(resp.status().is_success(), "GPU-Z download returned HTTP {}", resp.status());

        // Verify CrystalDiskInfo Shizuku URL returns 200/206
        let cdi = tools.iter().find(|t| t.id == "crystaldiskinfo").unwrap();
        let r4 = updater::resolve_remote_release(cdi, &settings).await.unwrap().unwrap();
        assert!(r4.download_url.contains("Shizuku.zip"));
        let resp4 = client.get(&r4.download_url).header("Range", "bytes=0-1023").send().await.unwrap();
        assert!(resp4.status().is_success(), "CrystalDiskInfo Shizuku returned HTTP {}", resp4.status());

        // Verify RTSS resolves from Scoop Extras with SHA-256
        let rtss = tools.iter().find(|t| t.id == "rtss").unwrap();
        let r5 = updater::resolve_remote_release(rtss, &settings).await.unwrap().unwrap();
        assert!(!r5.version.is_empty());
        assert!(r5.sha256.is_some());

        // Verify SMUDebugTool, y-cruncher, and Cinebench R23
        let smu = tools.iter().find(|t| t.id == "smudebugtool").unwrap();
        let r6 = updater::resolve_remote_release(smu, &settings).await.unwrap().unwrap();
        assert!(r6.download_url.contains("SMUDebugTool"));

        let yc = tools.iter().find(|t| t.id == "y-cruncher").unwrap();
        let r7 = updater::resolve_remote_release(yc, &settings).await.unwrap().unwrap();
        assert!(r7.download_url.contains("y-cruncher"));

        let r23 = tools.iter().find(|t| t.id == "cinebench-r23").unwrap();
        let r8 = updater::resolve_remote_release(r23, &settings).await.unwrap().unwrap();
        let resp8 = client.get(&r8.download_url).header("Range", "bytes=0-1023").send().await.unwrap();
        assert!(resp8.status().is_success(), "Cinebench R23 returned HTTP {}", resp8.status());
    }
}
