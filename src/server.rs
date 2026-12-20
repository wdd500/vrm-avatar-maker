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
/// A path that names a directory serves that directory's `index.html`, so the
/// editor can be opened as `/editor/` exactly like on the website.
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
    for candidate in [out.clone(), out.join("index.html")] {
        if let Ok(canonical) = candidate.canonicalize() {
            if canonical.starts_with(&canonical_root) && canonical.is_file() {
                return Some(canonical);
            }
        }
    }
    None
}

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8], head: bool) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    if !head {
        let _ = stream.write_all(body);
    }
    let _ = stream.flush();
}

/// Read one request line plus its headers. Browsers send headers in a single
/// packet for a plain GET, but a read that stops early must not lose the target.
fn read_request(stream: &mut TcpStream) -> Option<(String, String)> {
    let mut buf: Vec<u8> = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > 64 * 1024 {
                    return None;
                }
            }
            Err(_) => return None,
        }
    }
    if buf.is_empty() {
        return None;
    }
    let text = String::from_utf8_lossy(&buf);
    let mut lines = text.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_ascii_uppercase();
    let target = parts.next().unwrap_or("/");
    Some((method, target.to_string()))
}

fn handle(mut stream: TcpStream, root: &Path) {
    let (method, target) = match read_request(&mut stream) {
        Some(request) => request,
        None => return,
    };

    let path = match safe_path(root, &target) {
        Some(path) => path,
        None => {
            respond(&mut stream, "404 Not Found", "text/plain", b"not found", method == "HEAD");
            return;
        }
    };
    match std::fs::read(&path) {
        Ok(body) => respond(&mut stream, "200 OK", mime(&path), &body, method == "HEAD"),
        Err(_) => respond(&mut stream, "404 Not Found", "text/plain", b"not found", method == "HEAD"),
    }
}

/// Bind the loopback listener. `port == 0` asks the OS for a free port; a fixed
/// port is used by the one-click web package, where a stable origin also keeps
/// the page's language setting across restarts.
pub fn bind(port: u16) -> std::io::Result<(TcpListener, u16)> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let port = listener.local_addr()?.port();
    Ok((listener, port))
}

/// Serve requests until the listener is dropped. Each connection gets its own
/// thread on purpose: a browser keeps sockets open and opens extra ones it
/// never sends a request on (preconnect). If one such socket could block the
/// accept loop, the whole editor would stop loading assets. Each connection
/// also answers with `Connection: close`, so a socket is never held open
/// waiting for the next request.
pub fn run(listener: TcpListener, root: PathBuf) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let root = root.clone();
        std::thread::spawn(move || {
            // A client that connects and stays quiet must give up, not the server.
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(10)));
            let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(60)));
            handle(stream, &root);
        });
    }
}

/// Start the server in the background and return its chosen port. The thread
/// lives as long as the process; it holds no state that outlives the app.
#[allow(dead_code)] // used by the GPUI shell, not by the standalone local server
pub fn start(root: PathBuf) -> std::io::Result<u16> {
    let (listener, port) = bind(0)?;
    std::thread::spawn(move || run(listener, root));
    Ok(port)
}

/// Find the bundled `web/` folder whether the app runs from the source tree
/// (`cargo run`) or from a shipped folder with `web/` beside the executable.
#[allow(dead_code)] // used by the GPUI shell, not by the standalone local server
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
        // safe_path canonicalises, so compare against the canonicalised file.
        assert_eq!(safe_path(&root, "/a.js"), Some(file.canonicalize().unwrap()));
    }

    #[test]
    fn a_directory_resolves_to_its_index() {
        let root = std::env::temp_dir().join("vrm-server-test-index");
        let dir = root.join("editor");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("index.html"), "<html>ok</html>").unwrap();
        let want = dir.join("index.html").canonicalize().unwrap();
        assert_eq!(safe_path(&root, "/editor/"), Some(want.clone()));
        assert_eq!(safe_path(&root, "/editor"), Some(want));
    }

    // A browser opens sockets it never talks on (preconnect). That must not stop
    // the server from answering the real requests behind them - it used to.
    #[test]
    fn a_quiet_connection_does_not_block_the_next_one() {
        let root = std::env::temp_dir().join("vrm-server-test-live");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("a.js"), "still here").unwrap();
        let port = start(root).unwrap();

        let idle = TcpStream::connect(("127.0.0.1", port)).unwrap(); // connects, says nothing
        let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
        client.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        client.write_all(b"GET /a.js HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();

        let mut got = String::new();
        let _ = client.read_to_string(&mut got);
        assert!(got.starts_with("200 OK") || got.contains("200 OK"), "response: {got}");
        assert!(got.contains("still here"), "response: {got}");
        drop(idle);
    }

    #[test]
    fn head_asks_for_the_size_without_the_body() {
        let root = std::env::temp_dir().join("vrm-server-test-head");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("b.txt"), "0123456789").unwrap();
        let port = start(root).unwrap();
        let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
        client.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        client.write_all(b"HEAD /b.txt HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        let mut got = String::new();
        let _ = client.read_to_string(&mut got);
        assert!(got.contains("200 OK"), "response: {got}");
        assert!(got.contains("Content-Length: 10"), "response: {got}");
        assert!(!got.contains("0123456789"), "body sent for HEAD: {got}");
    }

    #[test]
    fn mime_types_for_editor_assets() {
        assert!(mime(Path::new("x.html")).starts_with("text/html"));
        assert!(mime(Path::new("x.js")).starts_with("text/javascript"));
        assert_eq!(mime(Path::new("x.png")), "image/png");
    }
}
