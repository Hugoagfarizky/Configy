//! The settings of each presence as a flat, checked list, for AI agents.
//! The app's own form (`Fields.tsx`) offers the same ones.

use serde_json::{json, Map, Value};

use super::{claude_template as template, config, object, save, Id, Paths};

const ACTIVITY: &str = "Activity type: 0 Playing, 2 Listening to, 3 Watching, 5 Competing in";
const ACTIVITY_TYPES: &[i64] = &[0, 2, 3, 5];

enum Kind {
    Switch(bool),
    Text(&'static str),
    Choice(i64, &'static [i64]),
}

struct Spec {
    key: &'static str,
    about: &'static str,
    kind: Kind,
}

const fn spec(key: &'static str, about: &'static str, kind: Kind) -> Spec {
    Spec { key, about, kind }
}

/// Defaults mirror DEFAULTS in each presence.js.
const GEMINI: &[Spec] = &[
    spec("showTitle", "Show the chat title", Kind::Switch(true)),
    spec("showWork", "Show the current activity (chatting, making images, Deep Research)", Kind::Switch(true)),
    spec("showElapsed", "Show the elapsed time", Kind::Switch(true)),
    spec("switchWithOthers", "Take turns with the other presences", Kind::Switch(true)),
    spec("details", "Line 1 when the chat title is hidden", Kind::Text("Ngobrol dengan Gemini")),
    spec("statusText", "Line 2; empty hides it", Kind::Text("Gemini")),
    spec("statusDisplayType", "Text in the member list: 0 app name, 1 line 2, 2 line 1", Kind::Choice(1, &[0, 1, 2])),
    spec("activityType", ACTIVITY, Kind::Choice(0, ACTIVITY_TYPES)),
];

const ANTIGRAVITY: &[Spec] = &[
    spec("showTitle", "Show the conversation title", Kind::Switch(true)),
    spec("showWorkspace", "Show the project", Kind::Switch(true)),
    spec("showStatus", "Show whether the agent works or waits", Kind::Switch(true)),
    spec("showModel", "Show the model", Kind::Switch(true)),
    spec("showModelIcon", "Show the model's icon", Kind::Switch(true)),
    spec("showElapsed", "Show the elapsed time", Kind::Switch(true)),
    spec("alwaysWorking", "Show as working even while the agent waits", Kind::Switch(false)),
    spec("workingText", "Text while the agent works", Kind::Text("✦ Agen bekerja")),
    spec("waitingText", "Text while the agent waits", Kind::Text("✧ Agen menunggu")),
    spec("activityType", ACTIVITY, Kind::Choice(0, ACTIVITY_TYPES)),
];

/// Setting key, the template element it hides, and what it does.
const CLAUDE_SWITCHES: [(&str, &str, &str); 9] = [
    ("showProject", "project", "Show the project"),
    ("showCost", "cost", "Show costs"),
    ("showModel", "model", "Show the model"),
    ("showTool", "tool", "Show the tool in use"),
    ("showFile", "file", "Show files and code stats"),
    ("showTokens", "tokens", "Show tokens"),
    ("showPrompts", "messages", "Show prompt counts"),
    ("showRotatingStats", "rotation", "Show streaks, totals and milestones that take turns"),
    ("showCustomButton", "button", "Show the custom button"),
];

const CLAUDE_OTHERS: [&str; 6] =
    ["showElapsed", "showGithubButton", "activityType", "buttonLabel", "buttonUrl", "lines"];

const STATUSES: [&str; 6] = ["working", "thinking", "compacting", "shipped", "notification", "idle"];

fn script_specs(id: Id) -> Option<&'static [Spec]> {
    match id {
        Id::Gemini => Some(GEMINI),
        Id::Antigravity => Some(ANTIGRAVITY),
        Id::Claude => None,
    }
}

fn setting(key: &str, about: &str, value: Value) -> Value {
    json!({ "key": key, "value": value, "description": about })
}

/// Every setting with its value now.
pub fn describe(paths: &Paths, id: Id) -> Result<Value, String> {
    let config = config(paths, id)?;
    let Some(specs) = script_specs(id) else {
        return Ok(describe_claude(&config, super::claude_vars(paths).ok().as_ref()));
    };
    let settings = specs.iter().map(|s| {
        let default = match s.kind {
            Kind::Switch(on) => json!(on),
            Kind::Text(text) => json!(text),
            Kind::Choice(n, _) => json!(n),
        };
        setting(s.key, s.about, config.get(s.key).cloned().unwrap_or(default))
    });
    Ok(json!({ "settings": settings.collect::<Vec<_>>() }))
}

fn describe_claude(config: &Value, vars: Option<&Value>) -> Value {
    let (base, hidden) = template::read_layout(config);
    let mut settings: Vec<Value> = CLAUDE_SWITCHES
        .iter()
        .map(|(key, element, about)| setting(key, about, json!(!hidden.iter().any(|h| h == element))))
        .collect();
    let on = |value: &Value| json!(value != &Value::Bool(false));
    settings.push(setting("showElapsed", "Show the elapsed time", on(&config["showElapsed"])));
    settings.push(setting(
        "showGithubButton",
        "Show a button to the project when it's a public GitHub repository",
        on(&config["presence"]["githubButton"]),
    ));
    settings.push(setting("activityType", ACTIVITY, json!(config["activityType"].as_i64().unwrap_or(0))));
    let button = &base["buttons"][0];
    settings.push(setting("buttonLabel", "Custom button's label, up to 32 characters", button["label"].clone()));
    settings.push(setting("buttonUrl", "Custom button's link, http or https", button["url"].clone()));
    let mut lines = Map::new();
    for status in STATUSES {
        let entry = &base["byStatus"][status];
        let line = |key: &str| entry[key].as_str().unwrap_or_default();
        lines.insert(status.into(), json!({ "line1": line("details"), "line2": line("state") }));
    }
    settings.push(setting(
        "lines",
        "Text per status, with {variables}. Pieces are separated by ' · '. Send only the statuses and lines to change. \
         These are the full texts: parts switched off above are left out on Discord.",
        Value::Object(lines),
    ));
    let names: Vec<&String> = vars.and_then(Value::as_object).into_iter().flat_map(|v| v.keys()).collect();
    json!({ "settings": settings, "variables": names })
}

/// Check every change first, then save them together.
pub fn change(paths: &Paths, id: Id, changes: &Map<String, Value>) -> Result<(), String> {
    if changes.is_empty() {
        return Err("No settings were given.".into());
    }
    let patch = match script_specs(id) {
        Some(specs) => script_patch(specs, changes)?,
        None => {
            let vars = if changes.contains_key("lines") { super::claude_vars(paths)? } else { Value::Null };
            claude_patch(&config(paths, id)?, changes, &vars)?
        }
    };
    save(paths, id, &patch)
}

fn script_patch(specs: &[Spec], changes: &Map<String, Value>) -> Result<Map<String, Value>, String> {
    for (key, value) in changes {
        let spec = specs.iter().find(|s| s.key == key).ok_or_else(|| unknown(key, specs.iter().map(|s| s.key)))?;
        match spec.kind {
            Kind::Switch(_) => {
                switch(key, value)?;
            }
            Kind::Text(_) => {
                text(key, value, 128)?;
            }
            Kind::Choice(_, allowed) => choice(key, value, allowed)?,
        }
    }
    Ok(changes.clone())
}

fn claude_patch(config: &Value, changes: &Map<String, Value>, vars: &Value) -> Result<Map<String, Value>, String> {
    let (mut base, mut hidden) = template::read_layout(config);
    let mut patch = Map::new();
    let mut github = None;
    let mut layout_changed = false;
    for (key, value) in changes {
        if let Some((_, element, _)) = CLAUDE_SWITCHES.iter().find(|(name, ..)| name == key) {
            hidden.retain(|h| h != element);
            if !switch(key, value)? {
                hidden.push((*element).into());
            }
            layout_changed = true;
            continue;
        }
        match key.as_str() {
            "showElapsed" => {
                patch.insert(key.clone(), json!(switch(key, value)?));
            }
            "showGithubButton" => github = Some(switch(key, value)?),
            "activityType" => {
                choice(key, value, ACTIVITY_TYPES)?;
                patch.insert(key.clone(), value.clone());
            }
            "buttonLabel" | "buttonUrl" => {
                set_button(&mut base, key, value)?;
                layout_changed = true;
            }
            "lines" => {
                set_lines(&mut base, value, vars)?;
                layout_changed = true;
            }
            _ => return Err(unknown(key, CLAUDE_SWITCHES.iter().map(|s| s.0).chain(CLAUDE_OTHERS))),
        }
    }
    if layout_changed {
        patch.extend(object(template::layout_patch(&base, &hidden)));
    }
    if let Some(on) = github {
        patch.entry("presence").or_insert_with(|| json!({}))["githubButton"] = json!(on);
    }
    Ok(patch)
}

fn set_button(base: &mut Value, key: &str, value: &Value) -> Result<(), String> {
    let (field, limit) = if key == "buttonLabel" { ("label", 32) } else { ("url", 512) };
    let given = text(key, value, limit)?.trim();
    if given.is_empty() {
        return Err(format!("{key} can't be empty. Use showCustomButton to hide the button."));
    }
    let link = given.starts_with("https://") || given.starts_with("http://");
    if field == "url" && (!link || given.contains(char::is_whitespace)) {
        return Err(format!("{key} must be an http or https link."));
    }
    if base["buttons"][0].is_null() {
        base["buttons"] = json!([{ "label": "Link", "url": "https://example.com" }]);
    }
    base["buttons"][0][field] = json!(given);
    Ok(())
}

fn set_lines(base: &mut Value, value: &Value, vars: &Value) -> Result<(), String> {
    let statuses = value.as_object().ok_or("lines must be an object such as {\"working\": {\"line1\": \"…\"}}.")?;
    for (status, lines) in statuses {
        if !STATUSES.contains(&status.as_str()) {
            return Err(unknown(status, STATUSES.into_iter()));
        }
        let lines = lines.as_object().ok_or_else(|| format!("lines.{status} must be an object with line1 or line2."))?;
        for (line, value) in lines {
            let field = match line.as_str() {
                "line1" => "details",
                "line2" => "state",
                _ => return Err(unknown(line, ["line1", "line2"].into_iter())),
            };
            let given = text(line, value, 256)?;
            for name in template::variables_in(given) {
                if vars.as_object().is_some_and(|known| !known.contains_key(name)) {
                    return Err(format!("{{{name}}} isn't a variable. get_presence lists them."));
                }
            }
            if !base["byStatus"][status].is_object() {
                base["byStatus"][status] = json!({});
            }
            base["byStatus"][status][field] = json!(given);
        }
    }
    Ok(())
}

fn switch(key: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{key} must be true or false."))
}

fn text<'a>(key: &str, value: &'a Value, limit: usize) -> Result<&'a str, String> {
    let text = value.as_str().ok_or_else(|| format!("{key} must be text."))?;
    if text.chars().count() > limit || text.contains(['\n', '\r']) {
        return Err(format!("{key} must be one line of at most {limit} characters."));
    }
    Ok(text)
}

fn choice(key: &str, value: &Value, allowed: &[i64]) -> Result<(), String> {
    match value.as_i64() {
        Some(n) if allowed.contains(&n) => Ok(()),
        _ => Err(format!("{key} must be one of {allowed:?}.")),
    }
}

fn unknown(key: &str, known: impl Iterator<Item = &'static str>) -> String {
    format!("\"{key}\" isn't known. Choose from: {}.", known.collect::<Vec<_>>().join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claude() -> Value {
        json!({"presence":{"largeImageText":"{modelPretty}","smallImageText":"{statusVerbose}",
            "byStatus":{"working":{"details":"Working in {project}","state":"{todayCostFmt} · {modelPretty}"}},
            "buttons":[{"label":"Get it","url":"https://example.com"}]}})
    }

    fn changed(config: &mut Value, changes: Value) -> Result<(), String> {
        let patch = claude_patch(config, &object(changes), &json!({"project":"x","modelPretty":"y"}))?;
        crate::config_file::merge(config.as_object_mut().unwrap(), &patch);
        Ok(())
    }

    #[test]
    fn claude_switches_hide_and_bring_back_the_text() {
        let mut config = claude();
        changed(&mut config, json!({"showCost":false,"showGithubButton":false})).unwrap();
        assert_eq!(config["presence"]["byStatus"]["working"]["state"], "{modelPretty}");
        assert_eq!(config["presence"]["githubButton"], false);
        changed(&mut config, json!({"lines":{"working":{"line1":"On {project}"}}})).unwrap();
        changed(&mut config, json!({"showCost":true})).unwrap();
        let working = &config["presence"]["byStatus"]["working"];
        assert_eq!(working["state"], "{todayCostFmt} · {modelPretty}");
        assert_eq!(working["details"], "On {project}");
        assert_eq!(config["presence"]["githubButton"], false);
    }

    #[test]
    fn bad_changes_are_refused() {
        for bad in [
            json!({"showCost":"no"}),
            json!({"nope":true}),
            json!({"activityType":1}),
            json!({"buttonUrl":"javascript:alert(1)"}),
            json!({"lines":{"working":{"line1":"{typo}"}}}),
            json!({"lines":{"sleeping":{"line1":"x"}}}),
        ] {
            assert!(changed(&mut claude(), bad.clone()).is_err(), "{bad}");
        }
        assert!(script_patch(GEMINI, &object(json!({"enabled":false}))).is_err());
        assert!(script_patch(GEMINI, &object(json!({"statusText":"a\nb"}))).is_err());
        assert!(script_patch(GEMINI, &object(json!({"statusText":"","showWork":false}))).is_ok());
    }
}
