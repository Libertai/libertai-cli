//! `libertai code` leaves none of the agent's background processes running
//! when it exits, whether the run succeeds or fails.
//!
//! A loopback server plays the model: it asks for one background command,
//! then ends the turn. No external network.
#![cfg(unix)]

use std::path::Path;
use std::time::{Duration, Instant};

use assert_cmd::Command;
use serde_json::{json, Value};

mod common;

fn wait_until(limit: Duration, condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    while !condition() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}

fn is_alive(pid: i32) -> bool {
    unsafe { libc::kill(pid, 0) == 0 }
}

fn chunk(delta: Value, finish: &str) -> String {
    let chunk = json!({
        "id": "x", "object": "chat.completion.chunk", "created": 1, "model": "m",
        "choices": [{ "index": 0, "delta": delta, "finish_reason": finish }],
    });
    format!("data: {chunk}\n\ndata: [DONE]\n\n")
}

/// Serves the model on a free port, which it returns. `last_status` is the
/// HTTP status of the answer that follows the background command.
fn serve_model(pid_file: &Path, last_status: u16) -> u16 {
    let server = tiny_http::Server::http("127.0.0.1:0").expect("bind loopback");
    let port = server.server_addr().to_ip().expect("ip address").port();
    let pid_file = pid_file.to_path_buf();
    std::thread::spawn(move || {
        for mut request in server.incoming_requests() {
            let body: Value = serde_json::from_reader(request.as_reader()).unwrap_or_default();
            let list = |key: &str| body[key].as_array().cloned().unwrap_or_default();
            let has_bash = list("tools")
                .iter()
                .any(|t| t["function"]["name"] == "bash");
            let started = list("messages").iter().any(|m| m["role"] == "tool");
            let (status, answer) = if has_bash && !started {
                let command = "echo $$ > pid; exec sleep 120";
                let arguments = json!({
                    "command": command, "description": "Start a server", "background": true,
                });
                let call = json!({ "tool_calls": [{
                    "index": 0, "id": "call_1", "type": "function",
                    "function": { "name": "bash", "arguments": arguments.to_string() },
                }] });
                (200, chunk(call, "tool_calls"))
            } else {
                if started {
                    wait_until(Duration::from_secs(10), || {
                        std::fs::metadata(&pid_file).is_ok_and(|file| file.len() > 0)
                    });
                }
                let status = if started { last_status } else { 200 };
                (status, chunk(json!({ "content": "done" }), "stop"))
            };
            let header = "content-type: text/event-stream".parse::<tiny_http::Header>();
            let _ = request.respond(
                tiny_http::Response::from_string(answer)
                    .with_status_code(status)
                    .with_header(header.unwrap()),
            );
        }
    });
    port
}

/// Runs a one-shot prompt that starts a background process. Returns whether
/// the run succeeded and whether the process outlived it.
fn run_with_background_process(last_status: u16) -> (bool, bool) {
    let home = common::fake_config_home();
    let project = home.path().join("project");
    std::fs::create_dir(&project).unwrap();
    let pid_file = project.join("pid");
    let port = serve_model(&pid_file, last_status);
    let config = json!({ "provider": { "mock": {
        "npm": "@ai-sdk/openai-compatible",
        "options": { "baseURL": format!("http://127.0.0.1:{port}/v1"), "apiKey": "x" },
        "models": { "m": { "name": "m", "tool_call": true } },
    } } });
    std::fs::write(project.join("opencode.json"), config.to_string()).unwrap();

    let output = Command::cargo_bin("libertai")
        .expect("libertai binary built")
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path())
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("XDG_CACHE_HOME", home.path().join("cache"))
        .env("OPENCODE_DISABLE_MODELS_FETCH", "1")
        .current_dir(&project)
        // The engine takes its project directory from here.
        .env("PWD", &project)
        .args(["code", "--provider", "mock", "--model", "m"])
        .args(["--dangerously-skip-permissions", "start a server"])
        .timeout(Duration::from_secs(60))
        .output()
        .expect("libertai ran");

    let stderr = String::from_utf8_lossy(&output.stderr);
    let pid = std::fs::read_to_string(&pid_file)
        .unwrap_or_else(|_| panic!("no background process was started; stderr:\n{stderr}"));
    let pid: i32 = pid.trim().parse().expect("a pid");
    let survived = !wait_until(Duration::from_secs(5), || !is_alive(pid));
    if survived {
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }
    (output.status.success(), survived)
}

#[test]
fn a_successful_run_leaves_no_background_process() {
    assert_eq!(run_with_background_process(200), (true, false));
}

#[test]
fn a_failed_run_leaves_no_background_process() {
    assert_eq!(run_with_background_process(400), (false, false));
}
