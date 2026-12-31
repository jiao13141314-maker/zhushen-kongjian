//! v0.16.0 migration launcher: the game is now the经典13本 portable web edition.
//! This small Tauri host resolves the bundled `portable/` directory, starts its
//! local Node server, then opens the local page in a native WebView window.
#![windows_subsystem = "windows"]

use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

struct ServerProcess(Mutex<Option<Child>>);

fn log_startup(message: &str) {
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::temp_dir().join("mgs_v0160_launcher.log"))
    {
        use std::io::Write;
        let _ = writeln!(file, "{message}");
    }
}

fn portable_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
        .join("portable")
}

fn wait_for_server(port: u16, attempts: u32) -> bool {
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
    for _ in 0..attempts {
        if TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

fn spawn_portable_server(root: &Path) -> Option<Child> {
    let node = root.join("runtime").join("node.exe");
    let script = root.join("choose.mjs");
    if !node.is_file() || !script.is_file() {
        return None;
    }
    let mut cmd = Command::new(node);
    cmd.current_dir(root)
        .arg(script)
        .arg("--no-open")
        .env("MGS_WEB_GATE_PORT", "5271")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Do not flash a console window when the wrapper launches its local server.
        cmd.creation_flags(0x08000000);
    }
    let spawned = cmd.spawn();
    if let Err(error) = &spawned {
        log_startup(&format!("spawn node failed: {error:?}"));
    }
    spawned.ok()
}

fn main() {
    tauri::Builder::default()
        // Restore the same manual repo updater as the old desktop build: check/download/install
        // are user-triggered from 设置 -> 检查更新; no silent install.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let root = portable_dir();
            log_startup(&format!("setup: exe={:?} root={:?}", std::env::current_exe(), root));
            let child = spawn_portable_server(&root);
            log_startup(&format!("spawned child={}", child.is_some()));
            let ready = wait_for_server(5271, 150);
            log_startup(&format!("server ready={ready}"));
            app.manage(ServerProcess(Mutex::new(child)));

            let url: tauri::Url = "http://127.0.0.1:5271/".parse().unwrap();
            let result = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("主神空间 v0.16.1")
                .inner_size(1440.0, 900.0)
                .build();
            log_startup(&format!("window build={:?}", result.as_ref().map(|_| "ok").map_err(|e| e.to_string())));
            result?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                if let Some(state) = window.try_state::<ServerProcess>() {
                    if let Ok(mut guard) = state.0.lock() {
                        if let Some(mut child) = guard.take() {
                            let _ = child.kill();
                        }
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("启动主神空间 v0.16.1 失败");
}
