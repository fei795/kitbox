use kitbox_core::hardware::{collect_hardware_snapshot, format_hardware_text};
use kitbox_core::models::AppSettings;
use kitbox_core::registry::builtin_tools;
use kitbox_core::updater::resolve_remote_release;

#[tokio::main]
async fn main() {
    println!("=== 1. 本机静态硬件配置清单采集测试 ===");
    match collect_hardware_snapshot() {
        Ok(snap) => println!("{}\n", format_hardware_text(&snap)),
        Err(e) => eprintln!("Hardware check failed: {e}\n"),
    }

    let tools = builtin_tools();
    println!("=== 2. 全部 {} 款工具上游滚动更新源并发解析测试 ===", tools.len());
    let settings = AppSettings {
        tools_dir: String::new(),
        proxy_url: None,
        github_mirror: None,
        theme: "system".into(),
        view_mode: "grid".into(),
        check_updates_on_startup: true,
    };

    let mut handles = Vec::new();
    for def in tools {
        let cfg = settings.clone();
        handles.push(tokio::spawn(async move {
            let res = resolve_remote_release(&def, &cfg).await;
            (def, res)
        }));
    }

    let mut ok = 0;
    let mut fail = 0;
    for h in handles {
        let (def, res) = h.await.unwrap();
        match res {
            Ok(Some(info)) => {
                ok += 1;
                println!(
                    "[OK] {:18} v{:12} | sha256={} | {}",
                    def.name,
                    info.version,
                    if info.sha256.is_some() { "yes" } else { "no " },
                    info.download_url
                );
            }
            Ok(None) => println!("[MANUAL] {}", def.name),
            Err(e) => {
                fail += 1;
                eprintln!("[FAIL] {:18} -> {}", def.name, e);
            }
        }
    }
    println!("\nSummary: {ok} succeeded, {fail} failed.");
    assert_eq!(fail, 0, "some upstream tool update sources failed");
}
