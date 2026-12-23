//! JSON-RPC 2.0, one message per line (the MCP stdio transport).

use std::io::{BufRead, Write};
use std::path::Path;

use serde_json::{Value, json};

use crate::tools;

/// A request above this is refused: no tool needs more, and an AI must not make the server hold a huge message.
const MAX_LINE_BYTES: usize = 2 * 1024 * 1024;
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];
const SKILL: &str = include_str!("../../../skills/moodle-craft-course/SKILL.md");

/// What the AI is told when it connects: the skill without its frontmatter, so a client that never loads skills still gets it.
fn instructions() -> String {
    let body = SKILL.splitn(3, "---").nth(2).unwrap_or(SKILL).trim();
    format!("Moodle Craft builds a Moodle course whose questions are checked against the teacher's documents. Call get_format_guide first.\n\n{body}")
}

fn reply(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn handle(message: &Value, course: Option<&Path>) -> Option<Value> {
    let id = message.get("id")?; // a notification has no id and gets no reply
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        return Some(error(id, -32600, "Invalid request"));
    };
    Some(match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or_default();
            let version = VERSIONS.iter().find(|v| **v == asked).unwrap_or(&VERSIONS[0]);
            reply(
                id,
                json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "moodle-craft", "version": env!("CARGO_PKG_VERSION")},
                    "instructions": instructions(),
                }),
            )
        }
        "ping" => reply(id, json!({})),
        "tools/list" => reply(id, json!({"tools": tools::list()})),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or_default();
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            let result = match course {
                Some(course) => tools::call(name, &args, course),
                None => Err("Moodle Craft no tiene ningún curso abierto. Pídele a la persona que abra o cree un curso en la ventana de Moodle Craft y vuelve a intentarlo.".to_string()),
            };
            let (text, is_error) = match result {
                Ok(text) => (text, false),
                Err(reason) => (reason, true),
            };
            reply(id, json!({"content": [{"type": "text", "text": text}], "isError": is_error}))
        }
        other => error(id, -32601, &format!("Method not found: {other}")),
    })
}

/// Read requests line by line until the input ends; every reply is one line on `output`.
pub fn serve(input: impl BufRead, output: impl Write, course: &Path) -> std::io::Result<()> {
    serve_with(input, output, || Some(course.to_path_buf()), |_| {})
}

/// Like `serve`, but the course is whatever the Moodle Craft window has open at the moment of each request.
pub fn serve_current(input: impl BufRead, output: impl Write, config_dir: &Path) -> std::io::Result<()> {
    serve_with(input, output, || moodle_craft_infrastructure::current_course(config_dir), |method| {
        use moodle_craft_infrastructure::{note_claude, ClaudeSign};
        match method {
            "initialize" => note_claude(config_dir, ClaudeSign::Connected),
            "tools/call" => note_claude(config_dir, ClaudeSign::Called),
            _ => {}
        }
    })
}

fn serve_with(input: impl BufRead, mut output: impl Write, course: impl Fn() -> Option<std::path::PathBuf>, seen: impl Fn(&str)) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        let line = line.trim_start_matches('\u{feff}').trim();
        if line.is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(line) {
            _ if line.len() > MAX_LINE_BYTES => Some(error(&Value::Null, -32600, "Request too large (limit 2 MiB)")),
            Ok(message) => {
                seen(message.get("method").and_then(Value::as_str).unwrap_or_default());
                handle(&message, course().as_deref())
            }
            Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
        };
        if let Some(response) = response {
            writeln!(output, "{response}")?;
            output.flush()?;
        }
    }
    Ok(())
}
