use std::io::Cursor;
use std::path::Path;

use moodle_craft_mcp::serve;
use serde_json::{Value, json};

fn session(lines: &[&str]) -> Vec<Value> {
    let input = lines.join("\n") + "\n";
    let mut out = Vec::new();
    serve(Cursor::new(input), &mut out, Path::new("/nonexistent/course.toml")).unwrap();
    String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn request(id: i64, method: &str, params: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

#[test]
fn should_answer_initialize_with_the_clients_protocol_version_when_supported() {
    let out = session(&[&request(1, "initialize", json!({"protocolVersion": "2024-11-05"}))]);
    assert_eq!(out[0]["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(out[0]["result"]["serverInfo"]["name"], "moodle-craft");
}

#[test]
fn should_answer_initialize_with_the_newest_version_when_the_clients_is_unknown() {
    let out = session(&[&request(1, "initialize", json!({"protocolVersion": "1999-01-01"}))]);
    assert_eq!(out[0]["result"]["protocolVersion"], "2025-06-18");
}

#[test]
fn should_list_tools_after_initialize() {
    let out = session(&[&request(1, "initialize", json!({})), &request(2, "tools/list", json!({}))]);
    let tools = out[1]["result"]["tools"].as_array().unwrap();
    assert!(!tools.is_empty());
    for t in tools {
        assert!(t["name"].is_string() && t["description"].is_string(), "{t}");
        assert_eq!(t["inputSchema"]["type"], "object", "{t}");
    }
}

#[test]
fn should_ignore_notifications_without_replying() {
    let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string();
    let out = session(&[&note, &request(7, "ping", json!({}))]);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["id"], 7);
}

#[test]
fn should_answer_ping() {
    assert_eq!(session(&[&request(3, "ping", json!({}))])[0]["result"], json!({}));
}

#[test]
fn should_answer_unknown_method_with_error_minus_32601() {
    assert_eq!(session(&[&request(3, "nope", json!({}))])[0]["error"]["code"], -32601);
}

#[test]
fn should_answer_a_malformed_line_with_error_minus_32700_and_keep_serving() {
    let out = session(&["{not json", &request(4, "ping", json!({}))]);
    assert_eq!(out[0]["error"]["code"], -32700);
    assert_eq!(out[1]["id"], 4);
}

#[test]
fn should_accept_a_bom_and_crlf_lines() {
    let line = format!("\u{feff}{}\r", request(5, "ping", json!({})));
    assert_eq!(session(&[&line])[0]["id"], 5);
}

#[test]
fn should_return_is_error_for_an_unknown_tool() {
    let out = session(&[&request(6, "tools/call", json!({"name": "delete_everything", "arguments": {}}))]);
    assert_eq!(out[0]["result"]["isError"], true);
    assert!(out[0]["result"]["content"][0]["text"].as_str().unwrap().contains("No existe la herramienta"));
}

#[test]
fn should_refuse_a_request_above_2_mib_and_keep_serving() {
    let big = request(8, "ping", json!({"pad": "x".repeat(2 * 1024 * 1024)}));
    let out = session(&[&big, &request(9, "ping", json!({}))]);
    assert_eq!(out[0]["error"]["code"], -32600);
    assert_eq!(out[1]["id"], 9);
}
