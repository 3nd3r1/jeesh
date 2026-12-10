mod common;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use common::TestTmux;
use jeesh::agent::AgentKind;
use jeesh::state::{AgentStatus, HookState, StateStore};
use jeesh::tmux::TmuxClient;
use jeesh::web::{WebContext, WebServer};
use serde_json::Value;

fn http_request(addr: SocketAddr, method: &str, path: &str, body: Option<&str>) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).expect("connect to web server");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();

    let payload = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    );
    stream.write_all(req.as_bytes()).unwrap();
    stream.flush().unwrap();

    let mut raw = String::new();
    stream.read_to_string(&mut raw).unwrap();

    let (head, resp_body) = raw.split_once("\r\n\r\n").expect("valid HTTP response");
    let status_line = head.lines().next().expect("status line");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .expect("status code")
        .parse::<u16>()
        .expect("numeric status");
    (status, resp_body.to_string())
}

#[test]
fn web_api_serves_index_agents_sessions_capture_send_and_errors() {
    let tmux = TestTmux::start();
    let script = tmux.tmpdir().join("mock-agy.sh");
    std::fs::write(
        &script,
        "printf 'READY_MARKER\\n'\nwhile IFS= read -r line; do\n  printf 'GOT:%s\\n' \"$line\"\ndone\n",
    )
    .unwrap();
    let pane_id = tmux.new_session(
        "webtest",
        &format!("bash -c 'exec -a agy bash \"{}\"'", script.display()),
    );

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));
    let state_dir = tmux.tmpdir().join("jeesh-state");
    let claude_dir = tmux.tmpdir().join("claude-sessions");
    let store = StateStore::new(&state_dir);

    // Wait for `exec -a agy` to be visible in tmux pane_current_command and print READY_MARKER.
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut ready = false;
    while Instant::now() < deadline {
        if let Ok(panes) = client.list_panes()
            && panes
                .iter()
                .any(|p| p.pane_id == pane_id && p.agent == Some(AgentKind::Agy))
            && let Ok(cap) = client.capture_pane(&pane_id)
            && cap.contains("READY_MARKER")
        {
            ready = true;
            break;
        }
        thread::sleep(Duration::from_millis(30));
    }
    assert!(ready, "mock agy pane never became ready");

    store
        .write(&HookState {
            pane: pane_id.clone(),
            agent: Some(AgentKind::Agy),
            status: AgentStatus::Idle,
            updated_at: 1_700_000_000,
            message: Some("Ready for input".to_string()),
            conversation_id: None,
            first_prompt: None,
        })
        .unwrap();

    let ctx = WebContext::new(client, store, claude_dir);
    let server = WebServer::bind("127.0.0.1", 0, ctx)
        .expect("bind ephemeral port")
        .spawn_background();
    let addr = server.addr();

    // 1. GET / serves embedded SPA with ANSI renderer, grid mode, and spawn modal.
    let (status, html) = http_request(addr, "GET", "/", None);
    assert_eq!(status, 200);
    assert!(html.contains("<html"));
    assert!(html.contains("EventSource"));
    assert!(html.contains("ansiToHtml"));
    assert!(html.contains("gridView"));
    assert!(html.contains("spawnModal"));
    assert!(html.contains("closePaneBtn"));
    assert!(html.contains("killModal"));
    assert!(html.contains("sortProjectBtn"));
    assert!(html.contains("data-choice=\"1\""));
    assert!(html.contains("data-choice=\"4\""));

    // 2. GET /api/agents returns discovered agy pane with hook state.
    let (status, body) = http_request(addr, "GET", "/api/agents", None);
    assert_eq!(status, 200);
    let agents: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(agents.len(), 1);
    assert_eq!(agents[0]["pane_id"], pane_id);
    assert_eq!(agents[0]["agent"], "agy");
    assert_eq!(agents[0]["status"], "idle");
    assert_eq!(agents[0]["message"], "Ready for input");

    // 3. GET /api/sessions lists tmux sessions including `webtest`.
    let (status, body) = http_request(addr, "GET", "/api/sessions", None);
    assert_eq!(status, 200);
    let sessions: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert!(sessions.iter().any(|s| s["name"] == "webtest"));

    // 4. GET /api/panes/%25N/capture returns live pane output.
    let encoded_pane = pane_id.replace('%', "%25");
    let (status, body) = http_request(
        addr,
        "GET",
        &format!("/api/panes/{encoded_pane}/capture?lines=100"),
        None,
    );
    assert_eq!(status, 200);
    let cap: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(cap["pane_id"], pane_id);
    assert!(cap["output"].as_str().unwrap().contains("READY_MARKER"));

    // 5. POST /api/panes/%25N/send delivers prompt text to the pane.
    let (status, body) = http_request(
        addr,
        "POST",
        &format!("/api/panes/{encoded_pane}/send"),
        Some(r#"{"message":"hello from web"}"#),
    );
    assert_eq!(status, 200, "send failed: {body}");

    let mut saw_echo = false;
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        let (_, cap_body) = http_request(
            addr,
            "GET",
            &format!("/api/panes/{encoded_pane}/capture"),
            None,
        );
        if cap_body.contains("GOT:hello from web") {
            saw_echo = true;
            break;
        }
        thread::sleep(Duration::from_millis(40));
    }
    assert!(saw_echo, "prompt sent via HTTP was not echoed by pane");

    // 5b. POST /api/panes/%25N/send with numbered choice + accept delivers `2` + Enter.
    let (status, body) = http_request(
        addr,
        "POST",
        &format!("/api/panes/{encoded_pane}/send"),
        Some(r#"{"key":"2"}"#),
    );
    assert_eq!(status, 200, "choice key send failed: {body}");
    let (status, body) = http_request(
        addr,
        "POST",
        &format!("/api/panes/{encoded_pane}/send"),
        Some(r#"{"key":"accept"}"#),
    );
    assert_eq!(status, 200, "accept key send failed: {body}");

    let mut saw_choice = false;
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        let (_, cap_body) = http_request(
            addr,
            "GET",
            &format!("/api/panes/{encoded_pane}/capture"),
            None,
        );
        if cap_body.contains("GOT:2") {
            saw_choice = true;
            break;
        }
        thread::sleep(Duration::from_millis(40));
    }
    assert!(
        saw_choice,
        "choice key sent via HTTP was not echoed by pane"
    );

    // 6. Error handling: missing pane -> 404, invalid pane -> 400, bad spawn -> 400/404.
    let (status, _) = http_request(addr, "GET", "/api/panes/%2599999/capture", None);
    assert_eq!(status, 404);

    let (status, _) = http_request(addr, "GET", "/api/panes/invalid/capture", None);
    assert_eq!(status, 400);

    let (status, _) = http_request(
        addr,
        "POST",
        "/api/spawn",
        Some(r#"{"session":"no-such-session","agent":"claude"}"#),
    );
    assert_eq!(status, 404);

    // 7. POST /api/panes/%25N/kill closes the pane, removes its hook state, and 404s on repeat.
    let state_file = state_dir.join(format!("{pane_id}.json"));
    assert!(state_file.exists());
    let (status, body) = http_request(
        addr,
        "POST",
        &format!("/api/panes/{encoded_pane}/kill"),
        None,
    );
    assert_eq!(status, 200, "kill failed: {body}");
    assert!(!state_file.exists(), "expected hook state to be removed");

    let (status, body) = http_request(addr, "GET", "/api/agents", None);
    assert_eq!(status, 200);
    let remaining: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert!(remaining.is_empty(), "expected closed pane to disappear");

    let (status, _) = http_request(
        addr,
        "POST",
        &format!("/api/panes/{encoded_pane}/kill"),
        None,
    );
    assert_eq!(status, 404);
}

#[test]
fn web_sse_endpoint_streams_agents_and_preview_events() {
    let tmux = TestTmux::start();
    let script = tmux.tmpdir().join("mock-claude.sh");
    std::fs::write(&script, "printf 'SSE_HELLO\\n'\nread -r dummy\n").unwrap();
    let pane_id = tmux.new_session(
        "ssetest",
        &format!("bash -c 'exec -a claude bash \"{}\"'", script.display()),
    );

    let client = TmuxClient::for_socket(tmux.socket(), Some(tmux.tmpdir().to_path_buf()));
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut ready = false;
    while Instant::now() < deadline {
        if let Ok(panes) = client.list_panes()
            && panes
                .iter()
                .any(|p| p.pane_id == pane_id && p.agent == Some(AgentKind::Claude))
            && let Ok(cap) = client.capture_pane(&pane_id)
            && cap.contains("SSE_HELLO")
        {
            ready = true;
            break;
        }
        thread::sleep(Duration::from_millis(30));
    }
    assert!(ready, "mock claude pane never became ready");

    let ctx = WebContext::new(
        client,
        StateStore::new(tmux.tmpdir().join("state")),
        tmux.tmpdir().join("claude"),
    );
    let server = WebServer::bind("127.0.0.1", 0, ctx)
        .expect("bind ephemeral port")
        .spawn_background();
    let addr = server.addr();

    let encoded_pane = pane_id.replace('%', "%25");
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write!(
        stream,
        "GET /api/events?pane={encoded_pane}&interval_ms=200 HTTP/1.1\r\nHost: {addr}\r\n\r\n"
    )
    .unwrap();
    stream.flush().unwrap();

    let mut reader = BufReader::new(stream);
    let mut status_line = String::new();
    reader.read_line(&mut status_line).unwrap();
    assert!(status_line.contains("200 OK"), "got: {status_line}");

    let mut is_event_stream = false;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        if line.to_ascii_lowercase().contains("text/event-stream") {
            is_event_stream = true;
        }
        if line == "\r\n" || line == "\n" || line.is_empty() {
            break;
        }
    }
    assert!(is_event_stream, "expected text/event-stream header");

    let mut saw_agents = false;
    let mut saw_preview = false;
    let mut current_event = String::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline && !(saw_agents && saw_preview) {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if let Some(ev) = trimmed.strip_prefix("event: ") {
            current_event = ev.to_string();
        } else if let Some(data) = trimmed.strip_prefix("data: ") {
            if current_event == "agents" && data.contains(&pane_id) {
                saw_agents = true;
            } else if current_event == "preview" && data.contains("SSE_HELLO") {
                saw_preview = true;
            }
        }
    }

    assert!(saw_agents, "expected SSE `agents` event with {pane_id}");
    assert!(saw_preview, "expected SSE `preview` event with SSE_HELLO");
}
