//! Local HTTP/1.1 + JSON + SSE server for `jeesh web`.
//!
//! Built directly on `std::net::TcpListener` with zero external web crate
//! dependencies, delegating all discovery, capture, send, and spawn operations
//! to the shared `jeesh` core engine.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::json;

use crate::agent::AgentKind;
use crate::claude::default_sessions_dir;
use crate::config::{DEFAULT_PREVIEW_LINES, load_config_or_default};
use crate::discovery::discover_agents;
use crate::state::{StateStore, validate_pane_id};
use crate::tmux::TmuxClient;
use crate::{Error, Result};

/// Default bind host for `jeesh web` (loopback only for safety).
pub const DEFAULT_HOST: &str = "127.0.0.1";

/// Default bind port for `jeesh web`.
pub const DEFAULT_PORT: u16 = 7777;

const MAX_HEADER_BYTES: usize = 64 * 1024;
const MAX_BODY_BYTES: usize = 1024 * 1024;
const DEFAULT_SSE_INTERVAL_MS: u64 = 150;
const MIN_SSE_INTERVAL_MS: u64 = 100;
const MAX_SSE_INTERVAL_MS: u64 = 5000;
const SSE_AGENTS_POLL_INTERVAL: Duration = Duration::from_secs(1);
const SSE_KEEPALIVE_INTERVAL: Duration = Duration::from_secs(15);

const INDEX_HTML: &str = include_str!("index.html");

/// Shared core-engine context used by HTTP request handlers.
#[derive(Debug, Clone)]
pub struct WebContext {
    pub tmux: TmuxClient,
    pub state_store: StateStore,
    pub claude_sessions_dir: PathBuf,
    pub preview_lines: usize,
    #[cfg(test)]
    spawn_cmd: Option<fn(AgentKind) -> String>,
}

impl WebContext {
    /// Build a context pointing at the ambient tmux server, runtime hook store,
    /// Claude sessions directory, and optional `config.toml` preview length.
    #[must_use]
    pub fn ambient() -> Self {
        let (config, warning) = load_config_or_default();
        if let Some(warning) = warning {
            eprintln!("jeesh: {warning}");
        }
        Self {
            tmux: TmuxClient::ambient(),
            state_store: StateStore::default_runtime(),
            claude_sessions_dir: default_sessions_dir(),
            preview_lines: config.preview_lines,
            #[cfg(test)]
            spawn_cmd: None,
        }
    }

    #[must_use]
    pub fn new(tmux: TmuxClient, state_store: StateStore, claude_sessions_dir: PathBuf) -> Self {
        Self {
            tmux,
            state_store,
            claude_sessions_dir,
            preview_lines: DEFAULT_PREVIEW_LINES,
            #[cfg(test)]
            spawn_cmd: None,
        }
    }
}

/// Bound local HTTP server for `jeesh web`.
pub struct WebServer {
    listener: TcpListener,
    addr: SocketAddr,
    ctx: Arc<WebContext>,
    shutdown: Arc<AtomicBool>,
}

/// Handle for a background [`WebServer`] thread (useful in integration tests).
pub struct WebServerHandle {
    addr: SocketAddr,
    shutdown: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl WebServerHandle {
    #[must_use]
    pub const fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn stop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        // Wake the blocking `accept()` call on the listener.
        let _ = TcpStream::connect(self.addr);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for WebServerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

impl WebServer {
    /// Bind a TCP listener at `host:port` using the supplied [`WebContext`].
    pub fn bind(host: &str, port: u16, ctx: WebContext) -> Result<Self> {
        let listener = TcpListener::bind((host, port))?;
        let addr = listener.local_addr()?;
        Ok(Self {
            listener,
            addr,
            ctx: Arc::new(ctx),
            shutdown: Arc::new(AtomicBool::new(false)),
        })
    }

    #[must_use]
    pub const fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Run the blocking HTTP accept loop until shutdown is signaled.
    pub fn run(self) -> Result<()> {
        for stream in self.listener.incoming() {
            if self.shutdown.load(Ordering::SeqCst) {
                break;
            }
            let Ok(stream) = stream else {
                continue;
            };
            let ctx = Arc::clone(&self.ctx);
            let shutdown = Arc::clone(&self.shutdown);
            thread::spawn(move || {
                handle_connection(stream, &ctx, &shutdown);
            });
        }
        Ok(())
    }

    /// Spawn the server on a background thread and return a stoppable handle.
    #[must_use]
    pub fn spawn_background(self) -> WebServerHandle {
        let addr = self.addr;
        let shutdown = Arc::clone(&self.shutdown);
        let join = thread::spawn(move || {
            let _ = self.run();
        });
        WebServerHandle {
            addr,
            shutdown,
            join: Some(join),
        }
    }
}

/// Start `jeesh web` on `host:port` and print the listening URL to stdout.
pub fn run_web(host: &str, port: u16) -> Result<()> {
    let server = WebServer::bind(host, port, WebContext::ambient())?;
    let addr = server.local_addr();
    println!("jeesh web listening on http://{addr}");
    if !addr.ip().is_loopback() {
        eprintln!(
            "jeesh: warning: bound to non-loopback address {addr} without authentication; restrict access via firewall or Tailscale"
        );
    }
    server.run()
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HttpRequest {
    method: String,
    path: String,
    query: HashMap<String, String>,
    body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HttpResponse {
    status: u16,
    reason: &'static str,
    content_type: &'static str,
    body: Vec<u8>,
}

impl HttpResponse {
    fn html(body: &str) -> Self {
        Self {
            status: 200,
            reason: "OK",
            content_type: "text/html; charset=utf-8",
            body: body.as_bytes().to_vec(),
        }
    }

    fn json(status: u16, value: &serde_json::Value) -> Self {
        let body = serde_json::to_vec(value).unwrap_or_else(|_| b"{}".to_vec());
        Self {
            status,
            reason: reason_phrase(status),
            content_type: "application/json; charset=utf-8",
            body,
        }
    }

    fn json_error(status: u16, message: impl Into<String>) -> Self {
        Self::json(status, &json!({ "error": message.into() }))
    }

    fn write_to(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        write!(
            stream,
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            self.status,
            self.reason,
            self.content_type,
            self.body.len()
        )?;
        stream.write_all(&self.body)?;
        stream.flush()
    }
}

const fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        _ => "Internal Server Error",
    }
}

fn handle_connection(mut stream: TcpStream, ctx: &WebContext, shutdown: &AtomicBool) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let request = match read_http_request(&mut stream) {
        Ok(Some(req)) => req,
        Ok(None) => return,
        Err((status, msg)) => {
            let _ = HttpResponse::json_error(status, msg).write_to(&mut stream);
            return;
        }
    };

    if request.method == "GET" && request.path == "/api/events" {
        handle_sse_stream(stream, &request, ctx, shutdown);
        return;
    }

    let response = dispatch_request(&request, ctx);
    let _ = response.write_to(&mut stream);
}

fn read_http_request(
    stream: &mut TcpStream,
) -> std::result::Result<Option<HttpRequest>, (u16, String)> {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    match reader.read_line(&mut request_line) {
        Ok(0) => return Ok(None),
        Ok(_) => {}
        Err(err) => return Err((400, format!("failed to read request line: {err}"))),
    }

    let mut total_header_bytes = request_line.len();
    let trimmed = request_line.trim_end_matches(['\r', '\n']);
    let mut parts = trimmed.split_whitespace();
    let Some(method) = parts.next() else {
        return Err((400, "empty HTTP request line".to_string()));
    };
    let Some(target) = parts.next() else {
        return Err((400, "missing HTTP request target".to_string()));
    };
    let Some(version) = parts.next() else {
        return Err((400, "missing HTTP version".to_string()));
    };
    if !version.starts_with("HTTP/1.") {
        return Err((400, format!("unsupported HTTP version: {version}")));
    }

    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .map_err(|err| (400, format!("failed to read headers: {err}")))?;
        if n == 0 {
            break;
        }
        total_header_bytes += n;
        if total_header_bytes > MAX_HEADER_BYTES {
            return Err((400, "HTTP headers too large".to_string()));
        }
        let header = line.trim_end_matches(['\r', '\n']);
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            content_length = value
                .trim()
                .parse::<usize>()
                .map_err(|_| (400, "invalid Content-Length header".to_string()))?;
        }
    }

    if content_length > MAX_BODY_BYTES {
        return Err((413, "request body too large".to_string()));
    }

    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader
            .read_exact(&mut body)
            .map_err(|err| (400, format!("failed to read request body: {err}")))?;
    }

    let (path, query) = split_target(target);
    Ok(Some(HttpRequest {
        method: method.to_string(),
        path,
        query,
        body,
    }))
}

fn split_target(target: &str) -> (String, HashMap<String, String>) {
    let (raw_path, raw_query) = match target.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (target, None),
    };

    let mut query = HashMap::new();
    if let Some(q) = raw_query {
        for pair in q.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (k, v) = match pair.split_once('=') {
                Some((k, v)) => (percent_decode(k), percent_decode(v)),
                None => (percent_decode(pair), String::new()),
            };
            query.insert(k, v);
        }
    }

    (raw_path.to_string(), query)
}

/// Percent-decode a URL path segment or query component (handling `%2537` -> `%37`).
#[must_use]
pub fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

const fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn dispatch_request(req: &HttpRequest, ctx: &WebContext) -> HttpResponse {
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => HttpResponse::html(INDEX_HTML),
        ("GET", "/api/agents") => handle_get_agents(ctx),
        ("GET", "/api/sessions") => handle_get_sessions(ctx),
        ("POST", "/api/spawn") => handle_post_spawn(&req.body, ctx),
        (_, path) if path.starts_with("/api/panes/") => dispatch_pane_route(req, path, ctx),
        (_, "/api/agents" | "/api/sessions" | "/api/spawn" | "/api/events") => {
            HttpResponse::json_error(405, format!("method {} not allowed", req.method))
        }
        _ => HttpResponse::json_error(404, format!("not found: {}", req.path)),
    }
}

fn dispatch_pane_route(req: &HttpRequest, path: &str, ctx: &WebContext) -> HttpResponse {
    let Some(rest) = path.strip_prefix("/api/panes/") else {
        return HttpResponse::json_error(404, "not found");
    };
    let Some((raw_pane, action)) = rest.split_once('/') else {
        return HttpResponse::json_error(404, format!("not found: {path}"));
    };
    let pane_id = percent_decode(raw_pane);
    if let Err(err) = validate_pane_id(&pane_id) {
        return HttpResponse::json_error(400, err.to_string());
    }

    match (req.method.as_str(), action) {
        ("GET", "capture") => {
            let lines = req
                .query
                .get("lines")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(ctx.preview_lines);
            match ctx.tmux.capture_pane_with_history(&pane_id, lines) {
                Ok(output) => {
                    HttpResponse::json(200, &json!({ "pane_id": pane_id, "output": output }))
                }
                Err(err) => error_to_response(err),
            }
        }
        ("POST", "send") => handle_post_send(&pane_id, &req.body, ctx),
        ("POST", "kill") => handle_post_kill(&pane_id, ctx),
        (_, "capture" | "send" | "kill") => {
            HttpResponse::json_error(405, format!("method {} not allowed", req.method))
        }
        _ => HttpResponse::json_error(404, format!("not found: {path}")),
    }
}

fn handle_get_agents(ctx: &WebContext) -> HttpResponse {
    match discover_agents(&ctx.tmux, &ctx.state_store, &ctx.claude_sessions_dir) {
        Ok(agents) => match serde_json::to_value(&agents) {
            Ok(val) => HttpResponse::json(200, &val),
            Err(err) => HttpResponse::json_error(500, format!("serialization error: {err}")),
        },
        Err(err) => error_to_response(err),
    }
}

fn handle_get_sessions(ctx: &WebContext) -> HttpResponse {
    match ctx.tmux.list_sessions() {
        Ok(sessions) => match serde_json::to_value(&sessions) {
            Ok(val) => HttpResponse::json(200, &val),
            Err(err) => HttpResponse::json_error(500, format!("serialization error: {err}")),
        },
        Err(err) => error_to_response(err),
    }
}

#[derive(Debug, Deserialize)]
struct SendPayload {
    message: Option<String>,
    key: Option<String>,
}

fn handle_post_send(pane_id: &str, body: &[u8], ctx: &WebContext) -> HttpResponse {
    let payload: SendPayload = match serde_json::from_slice(body) {
        Ok(p) => p,
        Err(err) => return HttpResponse::json_error(400, format!("invalid JSON body: {err}")),
    };

    match (payload.message, payload.key) {
        (Some(_), Some(_)) => {
            HttpResponse::json_error(400, "cannot specify both `message` and `key`")
        }
        (None, None) => HttpResponse::json_error(400, "must specify either `message` or `key`"),
        (Some(message), None) => {
            if message.trim().is_empty() {
                return HttpResponse::json_error(400, "prompt `message` cannot be empty");
            }
            match ctx.tmux.send_prompt(pane_id, &message) {
                Ok(()) => HttpResponse::json(200, &json!({ "ok": true })),
                Err(err) => error_to_response(err),
            }
        }
        (None, Some(key)) => match ctx.tmux.send_key(pane_id, &key) {
            Ok(()) => HttpResponse::json(200, &json!({ "ok": true })),
            Err(err) => error_to_response(err),
        },
    }
}

fn handle_post_kill(pane_id: &str, ctx: &WebContext) -> HttpResponse {
    match ctx.tmux.kill_pane(pane_id) {
        Ok(()) => {
            let _ = ctx.state_store.remove(pane_id);
            HttpResponse::json(200, &json!({ "ok": true }))
        }
        Err(err) => error_to_response(err),
    }
}

#[derive(Debug, Deserialize)]
struct SpawnPayload {
    session: String,
    agent: String,
}

fn handle_post_spawn(body: &[u8], ctx: &WebContext) -> HttpResponse {
    let payload: SpawnPayload = match serde_json::from_slice(body) {
        Ok(p) => p,
        Err(err) => return HttpResponse::json_error(400, format!("invalid JSON body: {err}")),
    };

    let Some(agent) = AgentKind::from_name(&payload.agent) else {
        return HttpResponse::json_error(
            400,
            format!(
                "unsupported agent {:?} (expected \"claude\" or \"agy\")",
                payload.agent
            ),
        );
    };

    #[cfg(test)]
    if let Some(builder) = ctx.spawn_cmd {
        let cmd = builder(agent);
        return match ctx.tmux.spawn_window(&payload.session, &cmd) {
            Ok(pane_id) => HttpResponse::json(201, &json!({ "pane_id": pane_id })),
            Err(err) => error_to_response(err),
        };
    }

    match ctx.tmux.spawn_agent_window(&payload.session, agent) {
        Ok(pane_id) => HttpResponse::json(201, &json!({ "pane_id": pane_id })),
        Err(err) => error_to_response(err),
    }
}

fn error_to_response(err: Error) -> HttpResponse {
    match err {
        Error::Parse(msg) => HttpResponse::json_error(400, msg),
        Error::Tmux(msg) => {
            let lower = msg.to_ascii_lowercase();
            if lower.contains("can't find ")
                || lower.contains("pane not found")
                || lower.contains("session not found")
            {
                HttpResponse::json_error(404, msg)
            } else {
                HttpResponse::json_error(500, msg)
            }
        }
        other => HttpResponse::json_error(500, other.to_string()),
    }
}

fn handle_sse_stream(
    mut stream: TcpStream,
    req: &HttpRequest,
    ctx: &WebContext,
    shutdown: &AtomicBool,
) {
    let header = concat!(
        "HTTP/1.1 200 OK\r\n",
        "Content-Type: text/event-stream\r\n",
        "Cache-Control: no-cache\r\n",
        "Connection: close\r\n",
        "X-Accel-Buffering: no\r\n\r\n",
    );
    if stream.write_all(header.as_bytes()).is_err() || stream.flush().is_err() {
        return;
    }

    let lines = req
        .query
        .get("lines")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(ctx.preview_lines);
    let interval_ms = req
        .query
        .get("interval_ms")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(DEFAULT_SSE_INTERVAL_MS)
        .clamp(MIN_SSE_INTERVAL_MS, MAX_SSE_INTERVAL_MS);
    let interval = Duration::from_millis(interval_ms);

    let mut tracked_panes: Vec<String> = Vec::new();
    if let Some(pane) = req.query.get("pane")
        && validate_pane_id(pane).is_ok()
    {
        tracked_panes.push(pane.clone());
    }
    if let Some(panes) = req.query.get("panes") {
        for candidate in panes.split(',') {
            let trimmed = candidate.trim();
            if validate_pane_id(trimmed).is_ok() && !tracked_panes.iter().any(|p| p == trimmed) {
                tracked_panes.push(trimmed.to_string());
            }
        }
    }

    let mut last_agents_sig: Option<String> = None;
    let mut last_agents_poll: Option<Instant> = None;
    let mut last_previews: HashMap<String, String> = HashMap::new();
    let mut last_write = Instant::now();

    while !shutdown.load(Ordering::SeqCst) {
        let mut wrote_any = false;

        let should_poll_agents =
            last_agents_poll.is_none_or(|t| t.elapsed() >= SSE_AGENTS_POLL_INTERVAL);
        if should_poll_agents {
            last_agents_poll = Some(Instant::now());
            if let Ok(agents) =
                discover_agents(&ctx.tmux, &ctx.state_store, &ctx.claude_sessions_dir)
            {
                // Ignore `window_activity` jitter on panes that already have a stable
                // hook or session timestamp so idle TUI redraws don't spam SSE updates.
                let sig = serde_json::to_string(
                    &agents
                        .iter()
                        .map(|a| {
                            let mut copy = a.clone();
                            if copy.status_updated_at.is_some() || copy.started_at.is_some() {
                                copy.window_activity = None;
                            }
                            copy
                        })
                        .collect::<Vec<_>>(),
                )
                .ok();
                if let (Some(sig), Ok(encoded)) = (sig, serde_json::to_string(&agents))
                    && last_agents_sig.as_deref() != Some(sig.as_str())
                {
                    if write_sse_event(&mut stream, "agents", &encoded).is_err() {
                        return;
                    }
                    last_agents_sig = Some(sig);
                    wrote_any = true;
                }
            }
        }

        for pane_id in &tracked_panes {
            if let Ok(output) = ctx.tmux.capture_pane_with_history(pane_id, lines)
                && last_previews.get(pane_id).map(String::as_str) != Some(output.as_str())
            {
                let payload = json!({ "pane_id": pane_id, "output": output }).to_string();
                if write_sse_event(&mut stream, "preview", &payload).is_err() {
                    return;
                }
                last_previews.insert(pane_id.clone(), output);
                wrote_any = true;
            }
        }

        if wrote_any {
            last_write = Instant::now();
        } else if last_write.elapsed() >= SSE_KEEPALIVE_INTERVAL {
            if stream.write_all(b": keepalive\n\n").is_err() || stream.flush().is_err() {
                return;
            }
            last_write = Instant::now();
        }

        // Sleep in short slices so server shutdown stays responsive.
        let mut remaining = interval;
        while remaining > Duration::ZERO && !shutdown.load(Ordering::SeqCst) {
            let step = remaining.min(Duration::from_millis(50));
            thread::sleep(step);
            remaining = remaining.saturating_sub(step);
        }
    }
}

fn write_sse_event(stream: &mut TcpStream, event: &str, data: &str) -> std::io::Result<()> {
    write!(stream, "event: {event}\ndata: {data}\n\n")?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_decodes_pane_ids_and_query_params() {
        assert_eq!(percent_decode("%2537"), "%37");
        assert_eq!(percent_decode("hello%20world"), "hello world");
        assert_eq!(percent_decode("%251%2C%252"), "%1,%2");
        assert_eq!(percent_decode("plain-text"), "plain-text");
        assert_eq!(percent_decode("%ZZ"), "%ZZ");
    }

    #[test]
    fn splits_target_path_and_decoded_query_map() {
        let (path, query) = split_target("/api/events?pane=%2537&lines=200&interval_ms=300");
        assert_eq!(path, "/api/events");
        assert_eq!(query.get("pane").map(String::as_str), Some("%37"));
        assert_eq!(query.get("lines").map(String::as_str), Some("200"));
        assert_eq!(query.get("interval_ms").map(String::as_str), Some("300"));
    }

    #[test]
    fn rejects_invalid_pane_id_and_unknown_routes() {
        let ctx = WebContext::new(
            TmuxClient::for_socket("jeesh-unused-unit-socket", None),
            StateStore::new(std::env::temp_dir().join("jeesh-web-unit-unused")),
            std::env::temp_dir().join("jeesh-web-unit-claude-unused"),
        );

        let bad_pane = HttpRequest {
            method: "GET".to_string(),
            path: "/api/panes/not-a-pane/capture".to_string(),
            query: HashMap::new(),
            body: Vec::new(),
        };
        assert_eq!(dispatch_request(&bad_pane, &ctx).status, 400);

        let not_found = HttpRequest {
            method: "GET".to_string(),
            path: "/api/nope".to_string(),
            query: HashMap::new(),
            body: Vec::new(),
        };
        assert_eq!(dispatch_request(&not_found, &ctx).status, 404);

        let bad_method = HttpRequest {
            method: "DELETE".to_string(),
            path: "/api/agents".to_string(),
            query: HashMap::new(),
            body: Vec::new(),
        };
        assert_eq!(dispatch_request(&bad_method, &ctx).status, 405);

        let bad_send = HttpRequest {
            method: "POST".to_string(),
            path: "/api/panes/%251/send".to_string(),
            query: HashMap::new(),
            body: br#"{"message":"hi","key":"Enter"}"#.to_vec(),
        };
        assert_eq!(dispatch_request(&bad_send, &ctx).status, 400);

        let bad_spawn = HttpRequest {
            method: "POST".to_string(),
            path: "/api/spawn".to_string(),
            query: HashMap::new(),
            body: br#"{"session":"main","agent":"bogus"}"#.to_vec(),
        };
        assert_eq!(dispatch_request(&bad_spawn, &ctx).status, 400);

        let bad_kill_method = HttpRequest {
            method: "GET".to_string(),
            path: "/api/panes/%251/kill".to_string(),
            query: HashMap::new(),
            body: Vec::new(),
        };
        assert_eq!(dispatch_request(&bad_kill_method, &ctx).status, 405);

        let bad_kill_pane = HttpRequest {
            method: "POST".to_string(),
            path: "/api/panes/not-a-pane/kill".to_string(),
            query: HashMap::new(),
            body: Vec::new(),
        };
        assert_eq!(dispatch_request(&bad_kill_pane, &ctx).status, 400);
    }

    #[test]
    fn post_spawn_launches_window_in_target_session_directory() {
        use std::fs;
        use std::process::Command;
        use std::sync::atomic::AtomicU64;

        static SEQ: AtomicU64 = AtomicU64::new(1);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let socket = format!("jeesh-web-spawn-{pid}-{id}");
        let tmpdir = std::env::temp_dir().join(format!("jws-{pid}-{id}"));
        let target_dir = tmpdir.join("web-project");
        fs::create_dir_all(&target_dir).unwrap();
        let canonical_target = fs::canonicalize(&target_dir).unwrap();
        let caller_cwd = fs::canonicalize(std::env::current_dir().unwrap()).unwrap();
        assert_ne!(canonical_target, caller_cwd);

        struct Guard {
            socket: String,
            tmpdir: PathBuf,
        }
        impl Drop for Guard {
            fn drop(&mut self) {
                let _ = Command::new("tmux")
                    .env_remove("TMUX")
                    .env_remove("TMUX_PANE")
                    .env("TMUX_TMPDIR", &self.tmpdir)
                    .args(["-L", &self.socket, "kill-server"])
                    .output();
                let _ = fs::remove_dir_all(&self.tmpdir);
            }
        }
        let _guard = Guard {
            socket: socket.clone(),
            tmpdir: tmpdir.clone(),
        };

        let status = Command::new("tmux")
            .env_remove("TMUX")
            .env_remove("TMUX_PANE")
            .env("TMUX_TMPDIR", &tmpdir)
            .args([
                "-L",
                &socket,
                "-f",
                "/dev/null",
                "new-session",
                "-d",
                "-s",
                "webproj",
                "-c",
                canonical_target.to_str().unwrap(),
                "sleep 300",
            ])
            .status()
            .unwrap();
        assert!(status.success());

        let client = TmuxClient::for_socket(&socket, Some(tmpdir.clone()));
        let mut ctx = WebContext::new(
            client.clone(),
            StateStore::new(tmpdir.join("state")),
            tmpdir.join("claude"),
        );
        ctx.spawn_cmd = Some(|agent| {
            format!(
                "bash -c 'exec -a {} bash -c \"read dummy\"'",
                agent.as_str()
            )
        });

        let req = HttpRequest {
            method: "POST".to_string(),
            path: "/api/spawn".to_string(),
            query: HashMap::new(),
            body: br#"{"session":"webproj","agent":"agy"}"#.to_vec(),
        };
        let resp = dispatch_request(&req, &ctx);
        assert_eq!(resp.status, 201);
        let parsed: serde_json::Value = serde_json::from_slice(&resp.body).unwrap();
        let pane_id = parsed["pane_id"].as_str().unwrap();
        assert!(pane_id.starts_with('%'));

        let mut matched = false;
        for _ in 0..80 {
            if let Ok(panes) = client.list_panes()
                && panes.iter().any(|p| {
                    p.pane_id == pane_id
                        && p.session_name == "webproj"
                        && p.agent == Some(AgentKind::Agy)
                        && fs::canonicalize(&p.cwd).ok().as_deref()
                            == Some(canonical_target.as_path())
                })
            {
                matched = true;
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(
            matched,
            "expected web spawn pane {pane_id} in webproj to start in {}",
            canonical_target.display()
        );
    }
}
