//! One-click local web package: a tiny loopback server for the bundled editor.
//!
//! The browser reads the real `web/` tree from this machine only. No port is
//! exposed outside localhost, nothing is uploaded, and no other tool has to be
//! installed. Closing this console stops the server.

#[path = "../server.rs"]
mod server;

use std::path::PathBuf;

fn main() {
    let dir = match std::env::var("VRM_WEB_DIR") {
        Ok(d) => PathBuf::from(d),
        Err(_) => std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.join("web")))
            .unwrap_or_else(|| PathBuf::from("web")),
    };
    if !dir.is_dir() {
        eprintln!("找不到网页目录 / web folder not found: {}", dir.display());
        std::process::exit(1);
    }

    let base: u16 = std::env::var("VRM_LOCAL_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8765);
    let mut chosen = None;
    for port in base..base.saturating_add(10) {
        if let Ok((listener, port)) = server::bind(port) {
            chosen = Some((listener, port));
            break;
        }
    }
    let Some((listener, port)) = chosen else {
        eprintln!("端口 {base}..{} 都被占用 / all local ports busy", base + 9);
        std::process::exit(1);
    };

    let url = format!("http://127.0.0.1:{port}/editor/");
    println!("VRM 化身工坊 · 本地网页版");
    println!("服务已启动 / server running: {url}");
    println!("浏览器正在打开；关闭此窗口即可停止服务。");
    println!("Close this window to stop the server. No data leaves this machine.");

    // Open the default browser on the editor's directory URL. No `?lang=`: the
    // fixed origin keeps the editor's own EN/中文 choice across restarts.
    if std::env::var("VRM_LOCAL_NO_BROWSER").is_err() {
        open_browser(&url);
    }

    server::run(listener, dir);
}

/// Ask Windows to open the URL with the user's default browser. ShellExecute
/// is the same call a double-clicked .url makes; going through `cmd /c start`
/// loses the empty quoted title and silently opens nothing.
#[cfg(windows)]
fn open_browser(url: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: *mut std::ffi::c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> *mut std::ffi::c_void;
    }
    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }
    let op = wide("open");
    let file = wide(url);
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if result as usize <= 32 {
        eprintln!("无法打开默认浏览器 / could not open the default browser: {}", result as usize);
    }
}

#[cfg(not(windows))]
fn open_browser(_url: &str) {}
