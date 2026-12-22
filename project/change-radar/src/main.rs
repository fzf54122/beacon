use beacon::{check, load, mark, save, Source};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
};

mod scheduler;
mod ui;

fn main() {
    let data = std::env::var_os("CHANGE_RADAR_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".local/share/change-radar/store.json")
        });
    let listener = match TcpListener::bind("127.0.0.1:8765") {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("无法监听 127.0.0.1:8765: {error}");
            std::process::exit(1);
        }
    };
    let store_lock = Arc::new(Mutex::new(()));
    if std::env::var_os("BEACON_NO_SCHEDULER").is_none() {
        let minutes = std::env::var("BEACON_POLL_MINUTES")
            .ok()
            .and_then(|n| n.parse::<u64>().ok())
            .unwrap_or(360)
            .max(60);
        if let Err(error) = scheduler::spawn(
            data.clone(),
            std::time::Duration::from_secs(minutes.saturating_mul(60)),
            Arc::clone(&store_lock),
        ) {
            eprintln!("自动检查未启动: {error}");
        }
    }
    println!("Beacon 1.0: http://127.0.0.1:8765");
    for incoming in listener.incoming() {
        match incoming {
            Ok(mut stream) => {
                let data = data.clone();
                let lock = Arc::clone(&store_lock);
                if let Err(error) =
                    thread::Builder::new()
                        .name("beacon-http".into())
                        .spawn(move || {
                            let _guard = lock
                                .lock()
                                .map_err(|_| std::io::Error::other("store lock poisoned"))?;
                            handle(&mut stream, &data)
                        })
                {
                    eprintln!("无法启动请求处理线程: {error}");
                }
            }
            Err(error) => eprintln!("连接失败: {error}"),
        }
    }
}
fn handle(stream: &mut TcpStream, path: &std::path::Path) -> std::io::Result<()> {
    stream.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
    let mut buf = vec![0; 16 * 1024];
    let n = stream.read(&mut buf)?;
    if n == 0 {
        return Ok(());
    }
    let request = String::from_utf8_lossy(&buf[..n]);
    let mut lines = request.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let headers: Vec<_> = lines.clone().take_while(|line| !line.is_empty()).collect();
    let host_ok = headers.iter().any(|line| {
        line.split_once(':')
            .is_some_and(|(k, v)| k.eq_ignore_ascii_case("host") && v.trim() == "127.0.0.1:8765")
    });
    let origin_ok = headers
        .iter()
        .filter(|line| {
            line.split_once(':')
                .is_some_and(|(k, _)| k.eq_ignore_ascii_case("origin"))
        })
        .all(|line| {
            line.split_once(':')
                .is_some_and(|(_, v)| v.trim() == "http://127.0.0.1:8765")
        });
    if !host_ok || !origin_ok {
        return respond(stream, 404, "text/plain", "not found");
    }
    let len = lines
        .clone()
        .take_while(|line| !line.is_empty())
        .find_map(|line| {
            line.split_once(':')
                .filter(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, v)| v.trim().parse::<usize>().ok())
        })
        .unwrap_or(0);
    if len > 8192 {
        return respond(stream, 413, "text/plain", "request too large");
    }
    if len > 0 && !method.eq_ignore_ascii_case("POST") {
        return respond(stream, 405, "text/plain", "method not allowed");
    }
    let header_end = request.find("\r\n\r\n").unwrap_or(n);
    let mut body = request
        .as_bytes()
        .get(header_end + 4..)
        .unwrap_or_default()
        .to_vec();
    while body.len() < len {
        let remaining = len - body.len();
        let mut more = vec![0; remaining];
        let got = stream.read(&mut more)?;
        if got == 0 {
            break;
        }
        body.extend_from_slice(&more[..got]);
    }
    let route = target.split('?').next().unwrap_or("/");
    if method == "GET" && route == "/" {
        return respond(stream, 200, "text/html; charset=utf-8", ui::PAGE);
    }
    if route.starts_with("/api/") && method != "GET" && method != "POST" {
        return respond(
            stream,
            405,
            "application/json",
            "{\"error\":\"method not allowed\"}",
        );
    }
    let mut store = match load(path) {
        Ok(s) => s,
        Err(e) => {
            return respond(
                stream,
                500,
                "application/json",
                &format!(
                    "{{\"error\":\"store unavailable: {}\"}}",
                    escape(&e.to_string())
                ),
            )
        }
    };
    if method == "GET" && route == "/api/metrics" {
        let unread = store
            .changes
            .iter()
            .filter(|c| !c.read && !c.hidden)
            .count();
        let starred = store.changes.iter().filter(|c| c.starred).count();
        let revisions = store
            .changes
            .iter()
            .map(|c| c.revisions.len())
            .sum::<usize>();
        return respond(stream,200,"application/json",&serde_json::json!({"changes":store.changes.len(),"unread":unread,"starred":starred,"revisions":revisions,"sources":store.sources.len()}).to_string());
    }
    if method == "GET" && route == "/api/export" {
        return respond(
            stream,
            200,
            "application/json; charset=utf-8",
            &serde_json::to_string_pretty(&store).unwrap_or_else(|_| "{}".into()),
        );
    }
    if method == "GET" && route == "/api/settings" {
        return respond(
            stream,
            200,
            "application/json",
            &serde_json::json!({"poll_minutes": store.poll_minutes, "interests": store.interests})
                .to_string(),
        );
    }
    if method == "GET" && route == "/api/state" {
        return respond(
            stream,
            200,
            "application/json",
            &serde_json::to_string(&store).unwrap_or_else(|_| "{}".into()),
        );
    }
    if method == "POST" && route == "/api/settings" {
        let settings: serde_json::Value = match serde_json::from_slice(&body) {
            Ok(value) => value,
            Err(_) => {
                return respond(
                    stream,
                    400,
                    "application/json",
                    "{\"error\":\"invalid settings JSON\"}",
                )
            }
        };
        if let Some(minutes) = settings.get("poll_minutes").and_then(|v| v.as_u64()) {
            if !(60..=10080).contains(&minutes) {
                return respond(
                    stream,
                    400,
                    "application/json",
                    "{\"error\":\"poll_minutes must be between 60 and 10080\"}",
                );
            }
            store.poll_minutes = minutes;
        }
        if let Some(interests) = settings.get("interests").and_then(|v| v.as_array()) {
            if interests.len() > 100
                || interests
                    .iter()
                    .any(|v| v.as_str().is_none_or(|s| s.len() > 100))
            {
                return respond(
                    stream,
                    400,
                    "application/json",
                    "{\"error\":\"invalid interests\"}",
                );
            }
            store.interests = interests
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
        }
        save(path, &store).map_err(|e| std::io::Error::other(e.to_string()))?;
        return respond(stream, 200, "application/json", "{\"ok\":true}");
    }
    if method == "POST" && route == "/api/check" {
        let result = check(&mut store, None);
        save(path, &store).map_err(|e| std::io::Error::other(e.to_string()))?;
        return respond(
            stream,
            200,
            "application/json",
            &serde_json::to_string(&result).unwrap_or_else(|_| "{}".into()),
        );
    }
    if method == "POST" && route.starts_with("/api/check/") {
        let id = &route[11..];
        if !store.sources.iter().any(|source| source.id == id) {
            return respond(
                stream,
                404,
                "application/json",
                "{\"error\":\"source not found\"}",
            );
        }
        let result = check(&mut store, Some(id));
        save(path, &store).map_err(|e| std::io::Error::other(e.to_string()))?;
        return respond(
            stream,
            200,
            "application/json",
            &serde_json::to_string(&result).unwrap_or_else(|_| "{}".into()),
        );
    }
    if method == "GET" && route == "/api/run" {
        return respond(
            stream,
            200,
            "application/json",
            &serde_json::to_string(&store.last_run).unwrap_or_else(|_| "null".into()),
        );
    }
    if method == "GET" && route.starts_with("/api/source/") {
        let id = &route[12..];
        let Some(source) = store.sources.iter().find(|source| source.id == id) else {
            return respond(
                stream,
                404,
                "application/json",
                "{\"error\":\"source not found\"}",
            );
        };
        let state = store.states.get(id);
        let changes: Vec<_> = store
            .changes
            .iter()
            .filter(|change| change.observation.source_id == id)
            .collect();
        return respond(
            stream,
            200,
            "application/json",
            &serde_json::json!({"source": source, "state": state, "changes": changes}).to_string(),
        );
    }
    if method == "POST" && route == "/api/source" {
        let source: Source = match serde_json::from_slice(&body) {
            Ok(source) => source,
            Err(_) => {
                return respond(
                    stream,
                    400,
                    "application/json",
                    "{\"error\":\"invalid source JSON\"}",
                )
            }
        };
        if source.id.is_empty()
            || source.id.len() > 64
            || !source
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || source.name.trim().is_empty()
        {
            return respond(
                stream,
                400,
                "application/json",
                "{\"error\":\"invalid source identity\"}",
            );
        }
        let url = match beacon::safe_url(&source.url) {
            Ok(url) => url,
            Err(_) => {
                return respond(
                    stream,
                    400,
                    "application/json",
                    "{\"error\":\"source must use a public HTTPS hostname\"}",
                )
            }
        };
        let candidate = Source {
            url: url.to_string(),
            pack_id: "custom".into(),
            enabled: false,
            ..source
        };
        if store
            .sources
            .iter()
            .any(|s| s.id == candidate.id || s.url == candidate.url)
        {
            return respond(
                stream,
                409,
                "application/json",
                "{\"error\":\"source already exists\"}",
            );
        }
        store.sources.push(candidate);
        save(path, &store).map_err(|e| std::io::Error::other(e.to_string()))?;
        return respond(stream, 201, "application/json", "{\"ok\":true}");
    }
    if method == "POST" && route.starts_with("/api/source/") {
        let id = &route[12..];
        if let Some(source) = store.sources.iter_mut().find(|source| source.id == id) {
            let action = String::from_utf8_lossy(&body);
            if !["enable", "disable"].contains(&action.as_ref()) {
                return respond(
                    stream,
                    400,
                    "application/json",
                    "{\"error\":\"invalid source update\"}",
                );
            }
            source.enabled = action == "enable";
            save(path, &store).map_err(|e| std::io::Error::other(e.to_string()))?;
            return respond(stream, 200, "application/json", "{\"ok\":true}");
        }
        return respond(
            stream,
            404,
            "application/json",
            "{\"error\":\"source not found\"}",
        );
    }

    if method == "POST" && route.starts_with("/api/change/") {
        let id = &route[12..];
        let action = String::from_utf8_lossy(&body);
        let changed = match action.as_ref() {
            "read" => mark(&mut store, id, Some(true), None, None),
            "unread" => mark(&mut store, id, Some(false), None, None),
            "star" => {
                let val = store
                    .changes
                    .iter()
                    .find(|c| c.id == id)
                    .is_some_and(|c| !c.starred);
                mark(&mut store, id, None, Some(val), None)
            }
            "hide" => mark(&mut store, id, None, None, Some(true)),
            _ => false,
        };
        if changed {
            save(path, &store).map_err(|e| std::io::Error::other(e.to_string()))?;
            return respond(stream, 200, "application/json", "{\"ok\":true}");
        }
        return respond(
            stream,
            404,
            "application/json",
            "{\"error\":\"change not found\"}",
        );
    }
    respond(stream, 404, "application/json", "{\"error\":\"not found\"}")
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn respond(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &str,
) -> std::io::Result<()> {
    let label = match status {
        200 => "OK",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Internal Server Error",
    };
    write!(stream,"HTTP/1.1 {status} {label}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; base-uri 'none'; frame-ancestors 'none'\r\nConnection: close\r\n\r\n{body}",body.len())?;
    stream.flush()
}
