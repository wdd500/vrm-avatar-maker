//! A loopback-only static file server for the bundled editor.
//!
//! The upstream editor is a static site that uses relative URLs and `fetch`, so
//! it needs an HTTP origin. Serving it from a thread inside this process keeps
//! the app fully local: no external server, no CDN, no network access off the
//! machine. The port is chosen by the OS, so two instances never collide.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};

fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "bin" | "glb" | "vrm" => "application/octet-stream",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(a), Some(b)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(a * 16 + b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// Resolve a URL path to a file under `root`, rejecting traversal attempts.
pub fn safe_path(root: &Path, url_path: &str) -> Option<PathBuf> {
    let clean = percent_decode(url_path.split(['?', '#']).next().unwrap_or(""));
    let mut out = root.to_path_buf();
    for part in Path::new(&clean).components() {
        match part {
            Component::Normal(p) => out.push(p),
            Component::RootDir => {}
            _ => return None,
        }
    }
    let canonical_root = root.canonicalize().ok()?;
    let canonical = out.canonicalize().ok()?;
    if canonical.starts_with(canonical_root) && canonical.is_file() {
        Some(canonical)
    } else {
        None
    }
}

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn handle(mut stream: TcpStream, root: &Path) {
    let mut buf = [0u8; 8192];
    let n = match stream.read(&mut buf) {
        Ok(n) => n,
        Err(_) => return,
    };
    let request = String::from_utf8_lossy(&buf[..n]);
    let target = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    if target.ends_with('/') {
        // Directory listings are handled by the caller supplying a full path.
        respond(&mut stream, "404 Not Found", "text/plain", b"not found");
        return;
    }

    match safe_path(root, target) {
        Some(path) => match std::fs::read(&path) {
            Ok(body) => respond(&mut stream, "200 OK", mime(&path), &body),
            Err(_) => respond(&mut stream, "404 Not Found", "text/plain", b"not found"),
        },
        None => respond(&mut stream, "404 Not Found", "text/plain", b"not found"),
    }
}

/// Start the server and return its chosen port. The thread lives as long as the
/// process; it holds no state that outlives the app.
pub fn start(root: PathBuf) -> std::io::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if let Ok(stream) = stream {
                handle(stream, &root);
            }
        }
    });
    Ok(port)
}

/// Find the bundled `web/` folder whether the app runs from the source tree
/// (`cargo run`) or from a shipped folder with `web/` beside the executable.
pub fn find_web_dir() -> PathBuf {
    if let Ok(value) = std::env::var("VRM_WEB_DIR") {
        let path = PathBuf::from(value);
        if path.join("editor").join("index.html").is_file() {
            return path;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..4 {
            if let Some(ref candidate) = dir {
                let web = candidate.join("web");
                if web.join("editor").join("index.html").is_file() {
                    return web;
                }
            }
            dir = dir.and_then(|p| p.parent().map(|q| q.to_path_buf()));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let web = cwd.join("web");
        if web.join("editor").join("index.html").is_file() {
            return web;
        }
    }
    PathBuf::from("web")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn rejects_parent_traversal() {
        let root = std::env::temp_dir().join("vrm-server-test-root");
        let _ = fs::create_dir_all(&root);
        assert_eq!(safe_path(&root, "/../secret.txt"), None);
        assert_eq!(safe_path(&root, "/%2e%2e/secret.txt"), None);
    }

    #[test]
    fn resolves_a_plain_asset() {
        let root = std::env::temp_dir().join("vrm-server-test-root");
        let _ = fs::create_dir_all(&root);
        let file = root.join("a.js");
        fs::write(&file, "ok").unwrap();
        assert_eq!(safe_path(&root, "/a.js"), Some(file));
    }

    #[test]
    fn mime_types_for_editor_assets() {
        assert!(mime(Path::new("x.html")).starts_with("text/html"));
        assert!(mime(Path::new("x.js")).starts_with("text/javascript"));
        assert_eq!(mime(Path::new("x.png")), "image/png");
    }
}
