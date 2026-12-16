//! Embedded Local Desktop Control Server (Pure Rust std::net — Zero Extra Crates)
//! Connects the embedded Bilingual Persian/English UI directly to this executable's real commands.

use serde_json::json;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const DESKTOP_UI_HTML: &str = include_str!("../ui/index.html");

fn bind_local_port() -> Result<(TcpListener, u16), String> {
    for port in 47890..=47920 {
        if let Ok(listener) = TcpListener::bind(("127.0.0.1", port)) {
            return Ok((listener, port));
        }
    }
    Err("Could not bind a local desktop UI port on 127.0.0.1 (47890-47920).".to_string())
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

fn strip_ansi_codes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if matches!(chars.peek(), Some('[')) {
                chars.next();
                for ch in chars.by_ref() {
                    if ch.is_ascii_alphabetic() {
                        break;
                    }
                }
                continue;
            }
        }
        out.push(c);
    }
    out
}

fn run_self_command(action: &str) -> serde_json::Value {
    let args: Vec<&str> = match action {
        "status" => vec!["status"],
        "unlock" => vec!["unlock"],
        "patch-files" => vec!["patch-files"],
        "dns" => vec!["dns"],
        "tune" => vec!["tune"],
        "diagnostics" => vec!["diagnostics"],
        "doctor" => vec!["doctor"],
        "doctor-fix" => vec!["doctor", "--fix"],
        "rollback" => vec!["rollback"],
        "report" => vec!["report"],
        _ => {
            return json!({
                "ok": false,
                "command": action,
                "exit_code": -1,
                "stdout": "",
                "stderr": "Unsupported command"
            });
        }
    };

    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            return json!({
                "ok": false,
                "command": action,
                "exit_code": -1,
                "stdout": "",
                "stderr": format!("Cannot locate executable: {e}")
            });
        }
    };

    match Command::new(exe).args(&args).output() {
        Ok(out) => {
            let stdout = strip_ansi_codes(&String::from_utf8_lossy(&out.stdout));
            let stderr = strip_ansi_codes(&String::from_utf8_lossy(&out.stderr));
            json!({
                "ok": out.status.success(),
                "command": action,
                "exit_code": out.status.code().unwrap_or(-1),
                "stdout": stdout.trim(),
                "stderr": stderr.trim()
            })
        }
        Err(e) => json!({
            "ok": false,
            "command": action,
            "exit_code": -1,
            "stdout": "",
            "stderr": format!("Execution failed: {e}")
        }),
    }
}

fn write_http_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn handle_client(mut stream: TcpStream, shutdown_flag: &Arc<AtomicBool>) {
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    });

    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0];
    let path = parts[1].split('?').next().unwrap_or("/");

    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().unwrap_or(0);
            }
        }
    }

    let mut body_bytes = vec![0u8; content_length.min(64 * 1024)];
    if content_length > 0 {
        let _ = reader.read_exact(&mut body_bytes);
    }

    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => {
            write_http_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                DESKTOP_UI_HTML.as_bytes(),
            );
        }
        ("GET", "/api/info") => {
            let payload = json!({
                "connected": true,
                "app": "antigravity-bypass",
                "version": env!("CARGO_PKG_VERSION"),
                "os": std::env::consts::OS,
                "arch": std::env::consts::ARCH,
                "license": "MIT",
                "default_lang": "fa",
                "repo": "https://github.com/bastehcheshm-wq/antigravity-bypass"
            })
            .to_string();
            write_http_response(&mut stream, "200 OK", "application/json; charset=utf-8", payload.as_bytes());
        }
        ("GET", "/api/status") => {
            let payload = run_self_command("status").to_string();
            write_http_response(&mut stream, "200 OK", "application/json; charset=utf-8", payload.as_bytes());
        }
        ("POST", "/api/run") => {
            let parsed: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap_or_else(|_| json!({}));
            let cmd = parsed.get("command").and_then(|v| v.as_str()).unwrap_or("");
            let payload = run_self_command(cmd).to_string();
            write_http_response(&mut stream, "200 OK", "application/json; charset=utf-8", payload.as_bytes());
        }
        ("POST", "/api/shutdown") => {
            shutdown_flag.store(true, Ordering::SeqCst);
            let payload = json!({ "ok": true }).to_string();
            write_http_response(&mut stream, "200 OK", "application/json; charset=utf-8", payload.as_bytes());
        }
        _ => {
            write_http_response(&mut stream, "404 Not Found", "text/plain; charset=utf-8", b"Not Found");
        }
    }
}

pub fn run_desktop_ui() {
    let (listener, port) = match bind_local_port() {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            eprintln!("Falling back to interactive terminal menu...");
            crate::ui::run_app();
            return;
        }
    };

    let url = format!("http://127.0.0.1:{port}");
    println!("============================================================");
    println!("  Antigravity Bypass Desktop UI (English / فارسی)");
    println!("  Open in browser: {url}");
    println!("  Press Ctrl+C or click Quit in the app window to exit.");
    println!("============================================================");

    open_browser(&url);

    let shutdown = Arc::new(AtomicBool::new(false));
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            handle_client(s, &shutdown);
        }
        if shutdown.load(Ordering::SeqCst) {
            break;
        }
    }
}
