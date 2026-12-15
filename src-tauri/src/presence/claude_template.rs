//! Show/hide parts of the claude-rpc card. The same rules as
//! `src/tools/presence/claudeTemplate.ts`, which has the full explanation;
//! `claudeTemplate.fixture.json` is tested against both, so they can't drift.

use serde_json::{json, Map, Value};

/// Which element a variable belongs to. First match wins.
const OWNERS: [(&str, &[&str]); 7] = [
    ("cost", &["cost", "budget", "cachesaved"]),
    ("tokens", &["token", "cachepct", "billable"]),
    ("messages", &["message", "prompt"]),
    ("file", &["file", "lines", "languag"]),
    ("model", &["model"]),
    ("tool", &["tool", "bash", "statusverbose"]),
    ("project", &["project", "dirname", "gitrepo", "concurrentlist"]),
];

fn owner_of(variable: &str) -> Option<&'static str> {
    let name = variable.to_ascii_lowercase();
    let owner = OWNERS.iter().find(|(_, parts)| parts.iter().any(|part| name.contains(part)));
    owner.map(|(element, _)| *element).or((name == "cwd").then_some("project"))
}

/// The names in `{braces}`.
pub fn variables_in(text: &str) -> Vec<&str> {
    let word = |name: &&str| !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    text.split('{').skip(1).filter_map(|rest| rest.split_once('}')).map(|(name, _)| name).filter(word).collect()
}

fn hides(hidden: &[String], element: &str) -> bool {
    hidden.iter().any(|h| h == element)
}

fn variable_hidden(name: &str, hidden: &[String]) -> bool {
    owner_of(name).is_some_and(|owner| hides(hidden, owner))
}

fn uses_hidden(text: &str, hidden: &[String]) -> bool {
    variables_in(text).iter().any(|name| variable_hidden(name, hidden))
}

fn filter_text(text: &str, hidden: &[String]) -> String {
    if !uses_hidden(text, hidden) {
        return text.to_owned();
    }
    let trimmed = if hides(hidden, "project") {
        text.replace(" in {project}", "").replace(" in {projectPretty}", "")
    } else {
        text.to_owned()
    };
    let pieces = trimmed.split('·').map(str::trim).filter(|piece| !piece.is_empty() && !uses_hidden(piece, hidden));
    pieces.collect::<Vec<_>>().join(" · ")
}

fn filter_frame(frame: &Value, hidden: &[String]) -> Value {
    let mut next = frame.clone();
    for key in ["details", "state", "largeImageText"] {
        if let Some(Value::String(text)) = next.get_mut(key) {
            *text = filter_text(text, hidden);
        }
    }
    next
}

/// A rotating stat about something hidden goes away whole.
fn keeps_meaning(frame: &Value, hidden: &[String]) -> bool {
    let needs_hidden = match &frame["requires"] {
        Value::String(name) => variable_hidden(name, hidden),
        Value::Array(names) => names.iter().filter_map(Value::as_str).any(|name| variable_hidden(name, hidden)),
        _ => false,
    };
    let details = frame["details"].as_str().unwrap_or_default();
    !needs_hidden && (details.is_empty() || !filter_text(details, hidden).is_empty())
}

pub fn apply_hidden(base: &Value, hidden: &[String]) -> Value {
    let mut by_status = Map::new();
    for (status, entry) in base["byStatus"].as_object().into_iter().flatten() {
        let mut next = filter_frame(entry, hidden);
        if let Some(rotation) = entry["rotation"].as_array() {
            next["rotation"] = if hides(hidden, "rotation") {
                json!([])
            } else {
                rotation.iter().filter(|f| keeps_meaning(f, hidden)).map(|f| filter_frame(f, hidden)).collect()
            };
        }
        by_status.insert(status.clone(), next);
    }
    let text = |key: &str| filter_text(base[key].as_str().unwrap_or_default(), hidden);
    let small = Some(text("smallImageText")).filter(|t| !t.is_empty()).unwrap_or_else(|| "{status}".into());
    json!({
        "largeImageText": text("largeImageText"),
        "smallImageText": small,
        "byStatus": by_status,
        "buttons": if hides(hidden, "button") { json!([]) } else { base["buttons"].clone() },
    })
}

/// The full templates and what is hidden. A hand edit made after Configy wins.
pub fn read_layout(config: &Value) -> (Value, Vec<String>) {
    let presence = &config["presence"];
    let or = |key: &str, default: Value| presence.get(key).filter(|v| !v.is_null()).cloned().unwrap_or(default);
    let small = presence["smallImageText"].as_str().filter(|t| !t.is_empty()).unwrap_or("{statusVerbose}");
    let current = json!({
        "largeImageText": or("largeImageText", json!("")),
        "smallImageText": small,
        "byStatus": or("byStatus", json!({})),
        "buttons": or("buttons", json!([])),
    });
    let saved = &config["_configy"];
    if let (true, Some(hidden)) = (saved["base"].is_object(), saved["hidden"].as_array()) {
        let hidden: Vec<String> = hidden.iter().filter_map(Value::as_str).map(String::from).collect();
        if apply_hidden(&saved["base"], &hidden) == current {
            return (saved["base"].clone(), hidden);
        }
    }
    (current, Vec::new())
}

pub fn layout_patch(base: &Value, hidden: &[String]) -> Value {
    json!({ "presence": apply_hidden(base, hidden), "_configy": { "base": base, "hidden": hidden } })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_typescript_rules() {
        let fixture: Value =
            serde_json::from_str(include_str!("../../../src/tools/presence/claudeTemplate.fixture.json")).unwrap();
        let base = &fixture["base"];
        for case in fixture["cases"].as_array().unwrap() {
            let hidden: Vec<String> = serde_json::from_value(case["hidden"].clone()).unwrap();
            assert_eq!(apply_hidden(base, &hidden), case["layout"], "hidden: {hidden:?}");
            assert_eq!(read_layout(&layout_patch(base, &hidden)), (base.clone(), hidden));
        }
    }

    #[test]
    fn a_hand_edit_becomes_the_new_full_template() {
        let base =
            json!({"largeImageText":"","smallImageText":"x","byStatus":{"idle":{"details":"{model}"}},"buttons":[]});
        let mut config = layout_patch(&base, &["model".into()]);
        config["presence"]["byStatus"]["idle"]["details"] = json!("Resting");
        let (read, hidden) = read_layout(&config);
        assert!(hidden.is_empty());
        assert_eq!(read["byStatus"]["idle"]["details"], "Resting");
    }
}
