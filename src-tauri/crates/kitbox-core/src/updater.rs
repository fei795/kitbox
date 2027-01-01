use crate::models::{
    AppSettings, DownloadProgress, RemoteReleaseInfo, ToolDefinition, ToolRuntimeState,
    UpdateSource,
};
use crate::state::find_executable;
use anyhow::{anyhow, bail, Context, Result};
use futures_util::StreamExt;
use regex::Regex;
use reqwest::redirect::Policy;
use reqwest::Client;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use walkdir::WalkDir;

const SEVENZ_MAGIC: &[u8; 6] = b"7z\xbc\xaf\x27\x1c";

pub fn build_http_client(settings: &AppSettings, follow_redirects: bool) -> Result<Client> {
    // Scoop's official User-Agent is recognized by TechPowerUp (GPU-Z) and SourceForge mirrors
    // for direct binary downloads without HTML countdowns or 404 rejections.
    build_http_client_with_ua(
        settings,
        follow_redirects,
        "Scoop/1.0 (+http://scoop.sh/) PowerShell/7.4 (Windows NT 10.0; Win64; x64; Desktop)",
    )
}

fn build_http_client_with_ua(
    settings: &AppSettings,
    follow_redirects: bool,
    ua: &str,
) -> Result<Client> {
    let mut builder = Client::builder()
        // Non-browser UA ensures SourceForge returns direct binary redirects instead of HTML.
        .user_agent(ua)
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(60));

    if !follow_redirects {
        builder = builder.redirect(Policy::none());
    }

    if let Some(proxy_str) = settings
        .proxy_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let proxy = reqwest::Proxy::all(proxy_str)
            .with_context(|| format!("无效的代理地址: {proxy_str}"))?;
        builder = builder.proxy(proxy);
    }

    builder.build().context("无法初始化 HTTP 客户端")
}

pub fn apply_github_mirror(url: &str, mirror: Option<&str>) -> String {
    let Some(prefix) = mirror.map(str::trim).filter(|s| !s.is_empty()) else {
        return url.to_string();
    };
    let is_github = url.starts_with("https://github.com/")
        || url.starts_with("https://raw.githubusercontent.com/");
    if !is_github {
        return url.to_string();
    }
    let normalized = if prefix.ends_with('/') {
        prefix.to_string()
    } else {
        format!("{prefix}/")
    };
    format!("{normalized}{url}")
}

/// Resolve latest upstream version & download metadata without hitting GitHub REST API rate limits.
pub async fn resolve_remote_release(
    def: &ToolDefinition,
    settings: &AppSettings,
) -> Result<Option<RemoteReleaseInfo>> {
    match &def.update_source {
        UpdateSource::Manual => Ok(None),
        UpdateSource::ScoopExtras {
            slug,
            variant_suffix,
        } => {
            let mut info = resolve_scoop_extras(slug, settings).await?;
            if let Some(suffix) = variant_suffix {
                apply_variant_suffix(&mut info, suffix);
            }
            Ok(Some(info))
        }
        UpdateSource::GitHubRelease {
            owner,
            repo,
            asset_regex,
        } => {
            let info = resolve_github_release(owner, repo, asset_regex, settings).await?;
            Ok(Some(info))
        }
        UpdateSource::DirectArchive {
            version,
            url,
            sha256,
            ..
        } => Ok(Some(RemoteReleaseInfo {
            version: version.clone(),
            download_url: url.clone(),
            sha256: sha256.clone(),
            extract_dir: None,
            rename_to: None,
            force_archive_ext: None,
            extra_persist: vec![],
        })),
    }
}

/// Rewrites e.g. `CrystalDiskInfo9_9_6.zip/download` -> `CrystalDiskInfo9_9_6Shizuku.zip/download`
/// and clears standard-edition sha256 since the variant zip has a different hash.
pub fn apply_variant_suffix(info: &mut RemoteReleaseInfo, suffix: &str) {
    let suffix = suffix.trim();
    if suffix.is_empty() {
        return;
    }
    let has_sf_dl = info.download_url.ends_with("/download");
    let base = if has_sf_dl {
        info.download_url.trim_end_matches("/download")
    } else {
        info.download_url.as_str()
    };
    if let Some(dot_idx) = base.rfind('.') {
        let prefix = &base[..dot_idx];
        let ext = &base[dot_idx..];
        if !prefix.to_lowercase().ends_with(&suffix.to_lowercase()) {
            let mut rewritten = format!("{prefix}{suffix}{ext}");
            if has_sf_dl {
                rewritten.push_str("/download");
            }
            info.download_url = rewritten;
            info.version = format!("{}-{suffix}", info.version);
            info.sha256 = None;
        }
    }
}

async fn resolve_scoop_extras(slug: &str, settings: &AppSettings) -> Result<RemoteReleaseInfo> {
    let raw_url = format!(
        "https://raw.githubusercontent.com/ScoopInstaller/Extras/master/bucket/{slug}.json"
    );
    let url = apply_github_mirror(&raw_url, settings.github_mirror.as_deref());
    let client = build_http_client(settings, true)?;
    let resp = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("请求 Scoop 清单失败 ({slug})"))?;
    if !resp.status().is_success() {
        bail!("Scoop 清单返回 HTTP {} ({slug})", resp.status());
    }
    let json: Value = resp.json().await.context("解析 Scoop 清单 JSON 失败")?;
    parse_scoop_manifest(&json)
}

pub fn parse_scoop_manifest(json: &Value) -> Result<RemoteReleaseInfo> {
    let version = json
        .get("version")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("Scoop 清单缺少 version 字段"))?
        .to_string();

    let arch64 = json.pointer("/architecture/64bit");
    let raw_url = arch64
        .and_then(|a| a.get("url"))
        .or_else(|| json.get("url"))
        .and_then(first_string)
        .ok_or_else(|| anyhow!("Scoop 清单缺少 64bit/通用 url 字段"))?;

    let raw_hash = arch64
        .and_then(|a| a.get("hash"))
        .or_else(|| json.get("hash"))
        .and_then(first_string);

    let sha256 = raw_hash.and_then(|h| parse_sha256_hash(&h));

    let extract_dir = arch64
        .and_then(|a| a.get("extract_dir"))
        .or_else(|| json.get("extract_dir"))
        .and_then(first_string);

    let extra_persist = extract_string_list(json.get("persist"));

    // Parse Scoop fragment conventions like `#/GPU-Z.exe` or `#/dl.7z`
    let (base_url, fragment) = match raw_url.split_once("#/") {
        Some((u, f)) => (u.to_string(), Some(f.to_string())),
        None => (raw_url, None),
    };

    let mut download_url = base_url;
    if download_url.contains("sourceforge.net/projects/")
        && !download_url.ends_with("/download")
    {
        download_url.push_str("/download");
    }

    let mut rename_to = None;
    let mut force_archive_ext = None;
    if let Some(frag) = fragment {
        let lower = frag.to_lowercase();
        if lower == "dl.7z" || lower.ends_with(".7z") {
            force_archive_ext = Some("7z".to_string());
        } else if lower.ends_with(".zip") {
            force_archive_ext = Some("zip".to_string());
        } else {
            rename_to = Some(frag);
        }
    }

    Ok(RemoteReleaseInfo {
        version,
        download_url,
        sha256,
        extract_dir,
        rename_to,
        force_archive_ext,
        extra_persist,
    })
}

async fn resolve_github_release(
    owner: &str,
    repo: &str,
    asset_regex: &str,
    settings: &AppSettings,
) -> Result<RemoteReleaseInfo> {
    let latest_url = format!("https://github.com/{owner}/{repo}/releases/latest");
    let client_no_redirect = build_http_client(settings, false)?;
    let resp = client_no_redirect
        .get(&latest_url)
        .send()
        .await
        .with_context(|| format!("获取 {owner}/{repo} 最新版本失败"))?;

    let location = resp
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| anyhow!("{owner}/{repo} 未返回 releases/latest 重定向"))?;

    let tag = location
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| anyhow!("无法从重定向地址解析 tag: {location}"))?
        .to_string();

    let expanded_url = format!("https://github.com/{owner}/{repo}/releases/expanded_assets/{tag}");
    let client = build_http_client(settings, true)?;
    let html = client
        .get(&expanded_url)
        .send()
        .await
        .with_context(|| format!("读取 {owner}/{repo} ({tag}) 附件列表失败"))?
        .text()
        .await?;

    let href_re = Regex::new(r#"href="([^"]+/releases/download/[^"]+)""#)?;
    let asset_re = Regex::new(asset_regex)?;

    let mut matched_href: Option<String> = None;
    let mut sha256_href: Option<String> = None;

    for cap in href_re.captures_iter(&html) {
        let href = &cap[1];
        let filename = href.rsplit('/').next().unwrap_or("");
        if matched_href.is_none() && asset_re.is_match(filename) {
            matched_href = Some(href.to_string());
        } else if filename.ends_with(".sha256") {
            sha256_href = Some(href.to_string());
        }
    }

    let href = matched_href.ok_or_else(|| {
        anyhow!("在 {owner}/{repo} ({tag}) 中未匹配到符合规则 {asset_regex} 的发行包")
    })?;

    let download_url = if href.starts_with("http") {
        href
    } else {
        format!("https://github.com{href}")
    };

    // Best-effort companion .sha256 fetch
    let mut sha256 = None;
    if let Some(sh) = sha256_href {
        let sha_url = apply_github_mirror(
            &if sh.starts_with("http") {
                sh
            } else {
                format!("https://github.com{sh}")
            },
            settings.github_mirror.as_deref(),
        );
        if let Ok(r) = client.get(&sha_url).send().await {
            if let Ok(txt) = r.text().await {
                if let Some(token) = txt.split_whitespace().next() {
                    sha256 = parse_sha256_hash(token);
                }
            }
        }
    }

    let clean_version = tag.trim_start_matches(['v', 'V']).to_string();
    Ok(RemoteReleaseInfo {
        version: clean_version,
        download_url,
        sha256,
        extract_dir: None,
        rename_to: None,
        force_archive_ext: None,
        extra_persist: vec![],
    })
}

/// Download, verify SHA-256, extract, preserve persisted user config, and atomically swap into `<tools_root>/<id>`.
pub async fn install_or_update_tool<F>(
    def: &ToolDefinition,
    release: &RemoteReleaseInfo,
    tools_root: &Path,
    settings: &AppSettings,
    mut on_progress: F,
) -> Result<ToolRuntimeState>
where
    F: FnMut(DownloadProgress),
{
    let tool_id = def.id.clone();
    fs::create_dir_all(tools_root)
        .with_context(|| format!("无法创建工具目录 {}", tools_root.display()))?;

    let cache_dir = tools_root.join(".cache");
    let staging_dir = tools_root.join(".staging").join(&def.id);
    fs::create_dir_all(&cache_dir)?;
    if staging_dir.exists() {
        fs::remove_dir_all(&staging_dir)?;
    }
    fs::create_dir_all(&staging_dir)?;

    let effective_url = apply_github_mirror(&release.download_url, settings.github_mirror.as_deref());
    on_progress(DownloadProgress {
        tool_id: tool_id.clone(),
        stage: "downloading".into(),
        downloaded_bytes: 0,
        total_bytes: None,
        percent: Some(0.0),
        message: format!("正在下载 {} v{}...", def.name, release.version),
    });

    let client = build_http_client(settings, true)?;
    let resp = client
        .get(&effective_url)
        .send()
        .await
        .with_context(|| format!("下载失败: {effective_url}"))?;

    if !resp.status().is_success() {
        bail!("下载服务器返回 HTTP {}", resp.status());
    }

    let total_bytes = resp.content_length();
    let download_file = cache_dir.join(format!("{}-{}.pkg", def.id, release.version.replace('/', "_")));
    let mut out = File::create(&download_file)?;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut stream = resp.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let bytes = chunk.context("下载流中断")?;
        out.write_all(&bytes)?;
        hasher.update(&bytes);
        downloaded += bytes.len() as u64;
        let percent = total_bytes.map(|t| {
            if t == 0 {
                0.0
            } else {
                (downloaded as f32 / t as f32 * 100.0).min(100.0)
            }
        });
        on_progress(DownloadProgress {
            tool_id: tool_id.clone(),
            stage: "downloading".into(),
            downloaded_bytes: downloaded,
            total_bytes,
            percent,
            message: format!("正在下载 {} v{}...", def.name, release.version),
        });
    }
    out.flush()?;
    drop(out);

    // Verify SHA-256 when provided
    if let Some(expected_sha) = &release.sha256 {
        on_progress(DownloadProgress {
            tool_id: tool_id.clone(),
            stage: "verifying".into(),
            downloaded_bytes: downloaded,
            total_bytes,
            percent: Some(100.0),
            message: "正在校验 SHA-256 完整性...".into(),
        });
        let actual_sha = format!("{:x}", hasher.finalize());
        if actual_sha.to_lowercase() != expected_sha.to_lowercase() {
            let _ = fs::remove_file(&download_file);
            bail!(
                "SHA-256 校验失败！预期 {}，实际 {}",
                &expected_sha[..12.min(expected_sha.len())],
                &actual_sha[..12]
            );
        }
    }

    on_progress(DownloadProgress {
        tool_id: tool_id.clone(),
        stage: "extracting".into(),
        downloaded_bytes: downloaded,
        total_bytes,
        percent: Some(100.0),
        message: "正在解压并保留现有配置...".into(),
    });

    // Extract according to package kind
    let pkg_kind = detect_package_kind(&release.download_url, release, &download_file)?;
    match pkg_kind {
        PackageKind::SingleExe(filename) => {
            fs::copy(&download_file, staging_dir.join(filename))?;
        }
        PackageKind::Zip => {
            extract_zip(&download_file, &staging_dir, release.extract_dir.as_deref())?;
        }
        PackageKind::SevenZ => {
            extract_7z_or_sfx(&download_file, &staging_dir, release.extract_dir.as_deref())?;
        }
    }

    // Handle nested NSIS installer inside RTSS zip package (portable unpack via 7z or silent NSIS)
    if def.id == "rtss" {
        unpack_rtss_nested_installer(&staging_dir)?;
    }

    let _ = fs::remove_file(&download_file);

    // Preserve user configuration files from the existing installation
    let target_dir = tools_root.join(&def.id);
    if target_dir.exists() {
        let mut persist_items = def.persist.clone();
        for p in &release.extra_persist {
            if !persist_items.iter().any(|x| x.eq_ignore_ascii_case(p)) {
                persist_items.push(p.clone());
            }
        }
        preserve_persisted_files(&target_dir, &staging_dir, &persist_items)?;
    }

    // Atomic directory swap with backup rollback
    let backup_dir = tools_root.join(".staging").join(format!("{}.bak", def.id));
    if backup_dir.exists() {
        let _ = fs::remove_dir_all(&backup_dir);
    }
    if target_dir.exists() {
        fs::rename(&target_dir, &backup_dir).with_context(|| {
            format!(
                "无法替换旧版本目录，请先关闭正在运行的 {}",
                def.name
            )
        })?;
    }
    if let Err(err) = fs::rename(&staging_dir, &target_dir) {
        if backup_dir.exists() {
            let _ = fs::rename(&backup_dir, &target_dir);
        }
        return Err(err).context("替换新版本目录失败，已回滚到旧版本");
    }
    if backup_dir.exists() {
        let _ = fs::remove_dir_all(&backup_dir);
    }

    let exe_path = find_executable(&target_dir, &def.executable_candidates)
        .ok_or_else(|| anyhow!("已解压，但在 {} 中未找到主程序", target_dir.display()))?;

    on_progress(DownloadProgress {
        tool_id,
        stage: "done".into(),
        downloaded_bytes: downloaded,
        total_bytes,
        percent: Some(100.0),
        message: format!("{} v{} 更新完成", def.name, release.version),
    });

    Ok(ToolRuntimeState {
        installed: true,
        installed_version: Some(release.version.clone()),
        install_dir: Some(target_dir.to_string_lossy().to_string()),
        executable_path: Some(exe_path.to_string_lossy().to_string()),
        locked: false,
        favorite: false,
        last_updated_at: Some(chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()),
        source_note: Some(def.update_source.display_label()),
    })
}

#[derive(Debug)]
enum PackageKind {
    SingleExe(String),
    Zip,
    SevenZ,
}

fn detect_package_kind(
    url: &str,
    release: &RemoteReleaseInfo,
    file_path: &Path,
) -> Result<PackageKind> {
    if let Some(ext) = &release.force_archive_ext {
        return match ext.as_str() {
            "7z" => Ok(PackageKind::SevenZ),
            "zip" => Ok(PackageKind::Zip),
            _ => bail!("不支持的归档类型: {ext}"),
        };
    }

    if let Some(rename) = &release.rename_to {
        if rename.to_lowercase().ends_with(".exe") {
            return Ok(PackageKind::SingleExe(rename.clone()));
        }
    }

    // Magic-byte sniffing (reliable even when URL ends with /download)
    let mut header = [0u8; 8];
    let mut f = File::open(file_path)?;
    let n = f.read(&mut header)?;
    if n >= 4 && &header[0..4] == b"PK\x03\x04" {
        return Ok(PackageKind::Zip);
    }
    if n >= 6 && &header[0..6] == SEVENZ_MAGIC {
        return Ok(PackageKind::SevenZ);
    }

    let lower_url = url.to_lowercase();
    if lower_url.contains(".zip") {
        return Ok(PackageKind::Zip);
    }
    if lower_url.contains(".7z") {
        return Ok(PackageKind::SevenZ);
    }

    let fallback_name = url
        .split('?')
        .next()
        .unwrap_or(url)
        .rsplit('/')
        .next()
        .filter(|s| s.to_lowercase().ends_with(".exe"))
        .unwrap_or("tool.exe")
        .to_string();
    Ok(PackageKind::SingleExe(fallback_name))
}

fn extract_zip(archive_path: &Path, dest_dir: &Path, strip_prefix: Option<&str>) -> Result<()> {
    let file = File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file).context("无法打开 ZIP 压缩包")?;
    let prefix = strip_prefix.map(|p| p.trim_matches(['/', '\\']).replace('\\', "/"));

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(enclosed) = entry.enclosed_name() else {
            continue;
        };
        let rel_str = enclosed.to_string_lossy().replace('\\', "/");
        let mapped = if let Some(ref pref) = prefix {
            if let Some(rest) = strip_case_insensitive_prefix(&rel_str, pref) {
                rest
            } else {
                continue;
            }
        } else {
            rel_str
        };

        if mapped.is_empty() {
            continue;
        }
        let out_path = dest_dir.join(&mapped);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out = File::create(&out_path)?;
            std::io::copy(&mut entry, &mut out)?;
        }
    }

    unwrap_single_root_if_needed(dest_dir, strip_prefix)?;
    Ok(())
}

/// Extracts both standard `.7z` archives and self-extracting 7z `.exe` (like DDU)
/// by scanning for the 7z signature header (`37 7A BC AF 27 1C`).
fn extract_7z_or_sfx(archive_path: &Path, dest_dir: &Path, strip_prefix: Option<&str>) -> Result<()> {
    let offset = find_7z_header_offset(archive_path)?
        .ok_or_else(|| anyhow!("未在安装包中找到有效的 7z 数据头"))?;

    let temp_extract = dest_dir.with_extension("7z_tmp");
    if temp_extract.exists() {
        fs::remove_dir_all(&temp_extract)?;
    }
    fs::create_dir_all(&temp_extract)?;

    if offset == 0 {
        sevenz_rust2::decompress_file(archive_path, &temp_extract)
            .map_err(|e| anyhow!("解压 7z 失败: {e}"))?;
    } else {
        let stripped = archive_path.with_extension("stripped.7z");
        let mut src = File::open(archive_path)?;
        src.seek(SeekFrom::Start(offset))?;
        let mut dst = File::create(&stripped)?;
        std::io::copy(&mut src, &mut dst)?;
        dst.flush()?;
        drop(dst);
        let res = sevenz_rust2::decompress_file(&stripped, &temp_extract);
        let _ = fs::remove_file(&stripped);
        res.map_err(|e| anyhow!("解压 7z 自解压包失败: {e}"))?;
    }

    // Move desired contents (handling optional extract_dir) into dest_dir
    let source_root = if let Some(pref) = strip_prefix {
        let exact = temp_extract.join(pref);
        if exact.is_dir() {
            exact
        } else {
            find_child_dir_ci(&temp_extract, pref).unwrap_or_else(|| temp_extract.clone())
        }
    } else {
        temp_extract.clone()
    };

    copy_dir_recursive(&source_root, dest_dir)?;
    let _ = fs::remove_dir_all(&temp_extract);
    unwrap_single_root_if_needed(dest_dir, strip_prefix)?;
    Ok(())
}

pub fn find_7z_header_offset(path: &Path) -> Result<Option<u64>> {
    let mut f = File::open(path)?;
    let mut buf = Vec::new();
    // 7z SFX stubs are typically 100 KB - 1 MB; scan up to first 4 MB.
    let mut handle = std::io::Read::by_ref(&mut f).take(4 * 1024 * 1024);
    handle.read_to_end(&mut buf)?;
    Ok(buf
        .windows(SEVENZ_MAGIC.len())
        .position(|w| w == SEVENZ_MAGIC)
        .map(|pos| pos as u64))
}

fn preserve_persisted_files(old_dir: &Path, new_dir: &Path, persist: &[String]) -> Result<()> {
    for rel in persist {
        let clean = rel.replace('\\', "/");
        let src = old_dir.join(&clean);
        if !src.exists() {
            continue;
        }
        let dst = new_dir.join(&clean);
        if src.is_file() {
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&src, &dst)?;
        } else if src.is_dir() {
            // Merge directory: copy user files/configs without clobbering newer binaries
            for entry in WalkDir::new(&src).into_iter().flatten() {
                let rel_path = match entry.path().strip_prefix(&src) {
                    Ok(p) => p,
                    Err(_) => continue,
                };
                let target = dst.join(rel_path);
                if entry.file_type().is_dir() {
                    fs::create_dir_all(&target)?;
                } else {
                    let ext = entry
                        .path()
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_lowercase();
                    let is_binary = matches!(ext.as_str(), "exe" | "dll" | "sys");
                    if !target.exists() || !is_binary {
                        if let Some(parent) = target.parent() {
                            fs::create_dir_all(parent)?;
                        }
                        fs::copy(entry.path(), &target)?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn unwrap_single_root_if_needed(dest_dir: &Path, strip_prefix: Option<&str>) -> Result<()> {
    if strip_prefix.is_some() {
        return Ok(());
    }
    let entries: Vec<_> = fs::read_dir(dest_dir)?.filter_map(|e| e.ok()).collect();
    if entries.len() == 1 && entries[0].file_type()?.is_dir() {
        let only_dir = entries[0].path();
        // Only unwrap if it contains executables or sub-assets (typical GitHub release zip wrapper)
        let has_exe = WalkDir::new(&only_dir)
            .max_depth(2)
            .into_iter()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(".exe"));
        if has_exe {
            let tmp_swap = dest_dir.with_extension("unwrap_tmp");
            fs::rename(&only_dir, &tmp_swap)?;
            copy_dir_recursive(&tmp_swap, dest_dir)?;
            let _ = fs::remove_dir_all(&tmp_swap);
        }
    }
    Ok(())
}

fn find_7z_executable() -> Option<PathBuf> {
    #[allow(unused_mut)]
    let mut candidates: Vec<PathBuf> = vec![PathBuf::from("7z"), PathBuf::from("7za")];
    #[cfg(target_os = "windows")]
    {
        candidates.push(PathBuf::from(r"C:\Program Files\7-Zip\7z.exe"));
        candidates.push(PathBuf::from(r"C:\Program Files (x86)\7-Zip\7z.exe"));
        if let Ok(profile) = std::env::var("USERPROFILE") {
            candidates.push(PathBuf::from(&profile).join(r"scoop\shims\7z.exe"));
            candidates.push(PathBuf::from(&profile).join(r"scoop\apps\7zip\current\7z.exe"));
        }
    }
    for cand in candidates {
        let ok = std::process::Command::new(&cand)
            .arg("i")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            return Some(cand);
        }
    }
    None
}

/// Unpacks `RTSSSetup*.exe` (NSIS-3 installer inside Guru3D's zip) into a clean portable RTSS directory.
/// Prefers 7-Zip portable NSIS extraction (zero UAC / zero registry); falls back on Windows to NSIS `/S /D=...`.
fn unpack_rtss_nested_installer(staging_dir: &Path) -> Result<()> {
    let installer = fs::read_dir(staging_dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| {
                        let lo = s.to_lowercase();
                        lo.contains("rtsssetup") && lo.ends_with(".exe")
                    })
                    .unwrap_or(false)
        });

    let Some(installer_path) = installer else {
        return Ok(());
    };

    let mut extracted = false;
    if let Some(sevenz) = find_7z_executable() {
        let mut cmd = std::process::Command::new(sevenz);
        cmd.args([
            "x",
            "-tNsis",
            "-y",
            &format!("-o{}", staging_dir.display()),
        ])
        .arg(&installer_path);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let status = cmd.status().context("调用 7z 解包 RTSS 安装包失败")?;
        if status.success() {
            extracted = true;
        }
    }

    #[cfg(target_os = "windows")]
    if !extracted {
        use std::os::windows::process::CommandExt;
        // Fallback when 7-Zip is not installed: invoke NSIS silent unpack to exact staging_dir
        let inst = installer_path.to_string_lossy().replace('\'', "''");
        let dest = staging_dir.to_string_lossy().replace('\'', "''");
        let ps = format!(
            "Start-Process -FilePath '{inst}' -ArgumentList '/S','/D={dest}' -Verb RunAs -Wait"
        );
        let status = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(0x0800_0000)
            .status()
            .context("静默解包 RTSS 安装包失败")?;
        if status.success() {
            extracted = true;
        }
    }

    if !extracted {
        bail!("RTSS 官方包为 NSIS 格式，请安装 7-Zip 或在 Windows 下以管理员权限完成解包");
    }

    // Mirror Scoop's post-unpack portable cleanup for RTSS
    let _ = fs::remove_file(&installer_path);
    for entry in fs::read_dir(staging_dir)?.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if name.starts_with('$')
            || name.contains("guru3d")
            || name.starts_with("uninstall")
            || name == "redist"
        {
            let p = entry.path();
            if p.is_dir() {
                let _ = fs::remove_dir_all(p);
            } else {
                let _ = fs::remove_file(p);
            }
        }
    }

    for dll in ["RTSSHooks.dll", "RTSSHooks64.dll"] {
        let copy_path = staging_dir.join(format!("{dll}.copy"));
        let target_path = staging_dir.join(dll);
        if copy_path.exists() && !target_path.exists() {
            let _ = fs::rename(&copy_path, &target_path);
        }
    }

    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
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

fn find_child_dir_ci(root: &Path, name: &str) -> Option<PathBuf> {
    let target = name.to_lowercase();
    fs::read_dir(root)
        .ok()?
        .filter_map(|e| e.ok())
        .find(|e| {
            e.file_type().map(|t| t.is_dir()).unwrap_or(false)
                && e.file_name().to_string_lossy().to_lowercase() == target
        })
        .map(|e| e.path())
}

fn strip_case_insensitive_prefix(path: &str, prefix: &str) -> Option<String> {
    let norm_p = path.trim_start_matches('/');
    let norm_pref = format!("{}/", prefix.trim_matches('/'));
    if norm_p.len() >= norm_pref.len()
        && norm_p[..norm_pref.len()].eq_ignore_ascii_case(&norm_pref)
    {
        Some(norm_p[norm_pref.len()..].to_string())
    } else {
        None
    }
}

fn first_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Array(arr) => arr.first().and_then(Value::as_str).map(String::from),
        _ => None,
    }
}

fn extract_string_list(v: Option<&Value>) -> Vec<String> {
    let Some(val) = v else {
        return vec![];
    };
    match val {
        Value::String(s) => vec![s.clone()],
        Value::Array(arr) => arr
            .iter()
            .filter_map(|item| match item {
                Value::String(s) => Some(s.clone()),
                Value::Array(pair) => pair.first().and_then(Value::as_str).map(String::from),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

fn parse_sha256_hash(raw: &str) -> Option<String> {
    let cleaned = raw.trim();
    if let Some(rest) = cleaned.strip_prefix("sha256:") {
        return Some(rest.trim().to_lowercase());
    }
    if cleaned.contains(':') {
        // sha512/sha1/md5 -> skip sha256 verification
        return None;
    }
    if cleaned.len() == 64 && cleaned.chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(cleaned.to_lowercase());
    }
    None
}
