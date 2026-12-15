//! MCP server over stdio, so AI agents can manage the presences.
//! One JSON-RPC message per line; nothing else may be printed to stdout.

use std::{
    fs,
    io::{self, BufRead, Write},
    path::Path,
    time::Duration,
};

use serde_json::{json, Map, Value};

use crate::{
    presence::{self, options, Id, Paths},
    process,
};

const PROTOCOLS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Configy manages the user's Discord Rich Presences for Claude, Gemini and Antigravity. \
Discord shows one card at a time: the app used last, out of those switched on. \
Call get_presence before update_presence to see the settings and their values. \
Changes are live and visible to the user's Discord friends, so make only the ones the user asked for.";

/// `configy-mcp` with no arguments serves; `--relay <file>` runs one call (see `relay`).
pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [flag, file] = args.as_slice() {
        if flag == "--relay" {
            return answer_relay(Path::new(file));
        }
    }
    let paths = match Paths::from_env() {
        Ok(paths) => paths,
        Err(err) => {
            eprintln!("configy-mcp: {err}");
            std::process::exit(1);
        }
    };
    let private = paths.roaming_is_private();
    let run = |name: &str, args: &Map<String, Value>| {
        if private {
            relay(&paths, name, args)
        } else {
            call(&paths, name, args)
        }
    };
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().split(b'\n') {
        let Ok(line) = line else { break };
        if line.trim_ascii().is_empty() {
            continue;
        }
        let reply = match serde_json::from_slice(&line) {
            Ok(message) => handle(&message, &run),
            Err(_) => Some(failure(Value::Null, -32700, "Parse error")),
        };
        if let Some(reply) = reply {
            if writeln!(out, "{reply}").and_then(|()| out.flush()).is_err() {
                break;
            }
        }
    }
}

type Run<'a> = &'a dyn Fn(&str, &Map<String, Value>) -> Result<Value, String>;

fn failure(id: Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn handle(message: &Value, run: Run) -> Option<Value> {
    let id = message.get("id")?.clone(); // no id: a notification, which gets no answer
    let Some(method) = message["method"].as_str() else {
        return Some(failure(id, -32600, "Invalid request"));
    };
    let params = &message["params"];
    let result = match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            json!({
                "protocolVersion": PROTOCOLS.iter().find(|p| **p == asked).unwrap_or(&PROTOCOLS[0]),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "configy", "title": "Configy", "version": env!("CARGO_PKG_VERSION") },
                "instructions": INSTRUCTIONS,
            })
        }
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools() }),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            if !tools().as_array().is_some_and(|all| all.iter().any(|tool| tool["name"] == name)) {
                return Some(failure(id, -32602, &format!("Unknown tool: {name}")));
            }
            let none = Map::new();
            let (text, failed) = match run(name, params["arguments"].as_object().unwrap_or(&none)) {
                Ok(Value::String(text)) => (text, false),
                Ok(value) => (serde_json::to_string_pretty(&value).unwrap_or_default(), false),
                Err(err) => (err, true),
            };
            json!({ "content": [{ "type": "text", "text": text }], "isError": failed })
        }
        _ => return Some(failure(id, -32601, &format!("Unknown method: {method}"))),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn tools() -> Value {
    let id = json!({ "type": "string", "enum": ["claude", "gemini", "antigravity"], "description": "Which presence" });
    let only_id = json!({ "type": "object", "properties": { "id": id }, "required": ["id"], "additionalProperties": false });
    let tool = |name: &str, title: &str, about: &str, read_only: bool, destructive: bool, input: &Value| {
        json!({
            "name": name,
            "title": title,
            "description": about,
            "inputSchema": input,
            "annotations": {
                "title": title,
                "readOnlyHint": read_only,
                "destructiveHint": destructive,
                "idempotentHint": true,
                "openWorldHint": false,
            },
        })
    };
    json!([
        tool(
            "list_presences",
            "List presences",
            "List the Discord presences: whether each is on, and its status. showing: its card is on Discord now. \
             waiting: on, but another app has the turn. appClosed: on, but its app isn't open. off. notInstalled. \
             error: see problem. data is what it last knew (chat title, project, model).",
            true,
            false,
            &json!({ "type": "object", "properties": {}, "additionalProperties": false }),
        ),
        tool(
            "get_presence",
            "Get a presence's settings",
            "Get one presence's status and every setting it has: key, current value and what it does. \
             For claude it also lists the {variables} its text can use.",
            true,
            false,
            &only_id,
        ),
        tool(
            "set_presence_enabled",
            "Turn a presence on or off",
            "Turn one presence on or off. Off removes its card from Discord and stays off after a restart.",
            false,
            false,
            &json!({
                "type": "object",
                "properties": { "id": id, "enabled": { "type": "boolean" } },
                "required": ["id", "enabled"],
                "additionalProperties": false,
            }),
        ),
        tool(
            "update_presence",
            "Change a presence's settings",
            "Change what a presence's card shows. Pass only the settings to change, with keys from get_presence, \
             e.g. {\"showTitle\": false}. If one is invalid, nothing is saved. The card updates within seconds. \
             Returns the settings as they are now.",
            false,
            false,
            &json!({
                "type": "object",
                "properties": {
                    "id": id,
                    "settings": { "type": "object", "description": "Setting keys and their new values", "minProperties": 1 },
                },
                "required": ["id", "settings"],
                "additionalProperties": false,
            }),
        ),
        tool(
            "restart_presence",
            "Restart a presence",
            "Restart a presence that is on, for example when its status is error.",
            false,
            false,
            &only_id,
        ),
        tool(
            "read_presence_log",
            "Read a presence's log",
            "Read the last lines of a presence's log, to find out why it isn't working.",
            true,
            false,
            &only_id,
        ),
        tool(
            "restore_original_settings",
            "Restore original settings",
            "Put back the settings from before Configy first changed them. Every later change to that presence's \
             settings is lost. On/off stays as it is. Only use it when the user asks for it.",
            false,
            true,
            &only_id,
        ),
    ])
}

fn call(paths: &Paths, name: &str, args: &Map<String, Value>) -> Result<Value, String> {
    if name == "list_presences" {
        return serde_json::to_value(presence::list(paths)).map_err(|err| err.to_string());
    }
    let id: Id = serde_json::from_value(args.get("id").cloned().unwrap_or_default())
        .map_err(|_| "id must be claude, gemini or antigravity.".to_string())?;
    match name {
        "get_presence" => {}
        "read_presence_log" => return Ok(json!(presence::log(paths, id))),
        "set_presence_enabled" => {
            let on = args.get("enabled").and_then(Value::as_bool).ok_or("enabled must be true or false.")?;
            presence::exclusive(paths, || presence::set_enabled(paths, id, on))?;
            return status(paths, id);
        }
        "restart_presence" => {
            if status(paths, id)?["enabled"] == false {
                return Err("It's off. Turn it on with set_presence_enabled.".into());
            }
            presence::exclusive(paths, || presence::restart(paths, id))?;
            return status(paths, id);
        }
        "update_presence" => {
            let settings = args.get("settings").and_then(Value::as_object).ok_or("settings must be an object.")?;
            presence::exclusive(paths, || options::change(paths, id, settings))?;
        }
        "restore_original_settings" => presence::exclusive(paths, || presence::restore_original(paths, id))?,
        _ => return Err(format!("Unknown tool: {name}")),
    }
    let mut about = status(paths, id)?;
    if about["status"] != "notInstalled" {
        if let (Value::Object(about), Value::Object(settings)) = (&mut about, options::describe(paths, id)?) {
            about.extend(settings);
        }
    }
    Ok(about)
}

fn status(paths: &Paths, id: Id) -> Result<Value, String> {
    let all = presence::list(paths);
    serde_json::to_value(all.iter().find(|p| p.id == id)).map_err(|err| err.to_string())
}

/// Run a call in a copy of this program outside the Claude desktop app's package.
///
/// Windows gives that app and everything it starts a private view of %APPDATA%.
/// From inside, Claude's config would be saved only to the private copy, and a
/// presence started there would read it. Processes started through WMI are outside.
fn relay(paths: &Paths, name: &str, args: &Map<String, Value>) -> Result<Value, String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let request = paths.temp.join(format!("configy-mcp-{}.json", std::process::id()));
    let reply = request.with_extension("reply");
    let _ = fs::remove_file(&reply);
    let body = json!({ "paths": paths, "name": name, "args": args });
    fs::write(&request, body.to_string()).map_err(|err| format!("Couldn't pass on the request ({err})."))?;
    let command = format!("\"{}\" --relay \"{}\"", exe.display(), request.display());
    let started = process::start_outside(&command);
    let answered = started.is_ok() && process::wait_until(Duration::from_secs(45), || reply.is_file());
    let text = fs::read(&reply);
    let _ = fs::remove_file(&request);
    let _ = fs::remove_file(&reply);
    started?;
    if !answered {
        return Err("Configy didn't answer in time. Check the status before trying again.".into());
    }
    let reply: Value = text
        .map_err(|err| err.to_string())
        .and_then(|text| serde_json::from_slice(&text).map_err(|err| err.to_string()))?;
    match reply["error"].as_str() {
        Some(err) => Err(err.into()),
        None => Ok(reply["value"].clone()),
    }
}

fn answer_relay(request: &Path) {
    let read = || -> Result<Value, String> {
        let bytes = fs::read(request).map_err(|err| err.to_string())?;
        let body: Value = serde_json::from_slice(&bytes).map_err(|err| err.to_string())?;
        let paths: Paths = serde_json::from_value(body["paths"].clone()).map_err(|err| err.to_string())?;
        let none = Map::new();
        call(&paths, body["name"].as_str().unwrap_or_default(), body["args"].as_object().unwrap_or(&none))
    };
    let reply = match read() {
        Ok(value) => json!({ "value": value }),
        Err(error) => json!({ "error": error }),
    };
    // Renamed into place, so the other side never reads half an answer.
    let tmp = request.with_extension("reply-tmp");
    if fs::write(&tmp, reply.to_string()).is_ok() {
        let _ = fs::rename(&tmp, request.with_extension("reply"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(message: Value) -> Option<Value> {
        handle(&message, &|name, _| if name == "restart_presence" { Err("no".into()) } else { Ok(json!({ "ran": name })) })
    }

    #[test]
    fn speaks_the_protocol() {
        let hello = ask(json!({"id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}})).unwrap();
        assert_eq!(hello["result"]["protocolVersion"], "2025-06-18");
        let newer = ask(json!({"id":1,"method":"initialize","params":{"protocolVersion":"2099-01-01"}})).unwrap();
        assert_eq!(newer["result"]["protocolVersion"], PROTOCOLS[0]);
        assert!(ask(json!({"method":"notifications/initialized"})).is_none());
        assert_eq!(ask(json!({"id":2,"method":"nope"})).unwrap()["error"]["code"], -32601);
        assert_eq!(ask(json!({"id":3,"method":"tools/call","params":{"name":"nope"}})).unwrap()["error"]["code"], -32602);
    }

    #[test]
    fn a_failed_tool_is_a_result_the_agent_can_read() {
        let ok = ask(json!({"id":1,"method":"tools/call","params":{"name":"list_presences"}})).unwrap();
        assert_eq!(ok["result"]["isError"], false);
        let failed = ask(json!({"id":1,"method":"tools/call","params":{"name":"restart_presence"}})).unwrap();
        assert_eq!(failed["result"]["isError"], true);
        assert_eq!(failed["result"]["content"][0]["text"], "no");
    }
}
