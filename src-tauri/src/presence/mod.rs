//! The Discord presences Configy manages.

mod claude;
mod claude_template;
pub mod options;
mod script;

use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::config_file;
use claude::Claude;
use script::Script;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Id {
    Claude,
    Gemini,
    Antigravity,
}

const ALL: [Id; 3] = [Id::Claude, Id::Gemini, Id::Antigravity];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    /// Its card is the one on Discord.
    Showing,
    /// Running, but another app has the turn.
    Waiting,
    /// Running, but the app it reports on isn't open.
    AppClosed,
    Off,
    NotInstalled,
    Error,
}

/// What a presence is doing right now.
pub struct State {
    enabled: bool,
    status: Status,
    /// Why the status is `error`.
    problem: Option<String>,
    /// What it last knew (chat title, project, model…), for the preview.
    data: Value,
}

impl State {
    fn new(enabled: bool, status: Status, data: Value) -> Self {
        Self { enabled, status, problem: None, data }
    }

    fn error(enabled: bool, problem: impl Into<String>, data: Value) -> Self {
        Self { enabled, status: Status::Error, problem: Some(problem.into()), data }
    }
}

const NOT_RUNNING: &str = "It's switched on but not running. Restart it, or check the log.";

#[derive(Debug, Serialize)]
pub struct Presence {
    pub id: Id,
    enabled: bool,
    status: Status,
    problem: Option<String>,
    data: Value,
    /// When its config last changed, so an open page notices an agent's edit.
    revision: u64,
}

/// Where things live. Tests point this at a temporary folder.
#[derive(Debug, Serialize, Deserialize)]
pub struct Paths {
    pub home: PathBuf,
    pub roaming: PathBuf,
    pub local: PathBuf,
    pub temp: PathBuf,
    /// Configy's own folder; holds the configs as they were before Configy.
    pub own: PathBuf,
}

impl Paths {
    pub fn from_env() -> Result<Self, String> {
        let dir = |name: &str| std::env::var_os(name).map(PathBuf::from).ok_or(format!("{name} isn't set."));
        let roaming = dir("APPDATA")?;
        Ok(Self {
            home: dir("USERPROFILE")?,
            own: roaming.join("com.configy.app"),
            roaming,
            local: dir("LOCALAPPDATA")?,
            temp: std::env::temp_dir(),
        })
    }

    /// True when Windows sends this process's %APPDATA% writes to a packaged
    /// app's private copy. Programs such an app starts are affected without
    /// having its package identity, so the only sure test is to write a file.
    pub fn roaming_is_private(&self) -> bool {
        let name = format!("configy-probe-{}", std::process::id());
        let probe = self.roaming.join(&name);
        if fs::write(&probe, "").is_err() {
            return false;
        }
        let packages = fs::read_dir(self.local.join("Packages")).into_iter().flatten().flatten();
        let found = packages.map(|dir| dir.path().join(r"LocalCache\Roaming").join(&name)).any(|copy| copy.is_file());
        let _ = fs::remove_file(&probe);
        found
    }

    fn script(&self, id: Id) -> Option<Script> {
        match id {
            Id::Gemini => Some(Script::new(self.home.join(".gemini-rpc"), "gemini-rpc.vbs")),
            Id::Antigravity => Some(Script::new(self.home.join(".antigravity-rpc"), "antigravity-rpc.vbs")),
            Id::Claude => None,
        }
    }

    /// Every file that holds this presence's config. The first is the main one.
    fn config_files(&self, id: Id) -> Vec<PathBuf> {
        match self.script(id) {
            Some(script) => vec![script.config()],
            None => Claude::new(self).config_files(),
        }
    }

    fn original(&self, id: Id) -> PathBuf {
        let name = match id {
            Id::Claude => "claude.json",
            Id::Gemini => "gemini.json",
            Id::Antigravity => "antigravity.json",
        };
        self.own.join("originals").join(name)
    }
}

pub fn list(paths: &Paths) -> Vec<Presence> {
    ALL.iter()
        .map(|&id| {
            let State { enabled, status, problem, data } = match paths.script(id) {
                Some(script) => script.state(),
                None => Claude::new(paths).state(),
            };
            let revision = modified_ms(&paths.config_files(id)[0]);
            Presence { id, enabled, status, problem, data, revision }
        })
        .collect()
}

/// One change at a time, across the app and any MCP servers.
pub fn exclusive<T>(paths: &Paths, work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let fail = |err: std::io::Error| format!("Couldn't lock the settings ({err}).");
    fs::create_dir_all(&paths.own).map_err(fail)?;
    let lock = fs::File::create(paths.own.join("changing.lock")).map_err(fail)?;
    lock.lock().map_err(fail)?; // released when the file closes
    work()
}

pub fn set_enabled(paths: &Paths, id: Id, on: bool) -> Result<(), String> {
    match paths.script(id) {
        Some(script) => {
            keep_original(paths, id)?;
            script.set_enabled(on)
        }
        None => Claude::new(paths).set_enabled(on),
    }
}

pub fn restart(paths: &Paths, id: Id) -> Result<(), String> {
    match paths.script(id) {
        Some(script) => script.restart(),
        None => Claude::new(paths).restart(),
    }
}

/// The config in use. Claude's comes with its defaults filled in.
pub fn config(paths: &Paths, id: Id) -> Result<Value, String> {
    match id {
        Id::Claude => Claude::new(paths).effective_config(),
        _ => config_file::read(&paths.config_files(id)[0]).map(Value::Object),
    }
}

pub fn save(paths: &Paths, id: Id, patch: &Map<String, Value>) -> Result<(), String> {
    if patch.contains_key("enabled") {
        return Err("Use the switch to turn a presence on or off.".into());
    }
    keep_original(paths, id)?;
    for file in paths.config_files(id) {
        config_file::patch(&file, patch)?;
    }
    Ok(())
}

/// Put back the config from before Configy's first change. On/off stays as it is.
pub fn restore_original(paths: &Paths, id: Id) -> Result<(), String> {
    let kept = paths.original(id);
    if !kept.exists() {
        return Ok(()); // never changed by Configy
    }
    let original = config_file::read(&kept)?;
    for file in paths.config_files(id) {
        let mut restored = original.clone();
        if let Some(enabled) = config_file::read(&file)?.get("enabled") {
            restored.insert("enabled".into(), enabled.clone());
        }
        config_file::write(&file, &restored)?;
    }
    Ok(())
}

fn keep_original(paths: &Paths, id: Id) -> Result<(), String> {
    let kept = paths.original(id);
    if kept.exists() {
        return Ok(());
    }
    config_file::write(&kept, &config_file::read(&paths.config_files(id)[0])?)
}

pub fn log(paths: &Paths, id: Id) -> String {
    let file = match paths.script(id) {
        Some(script) => script.log(),
        None => Claude::new(paths).log(),
    };
    let text = tail(&file, 24 * 1024);
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(120)..].join("\n")
}

/// Values for Claude's `{variables}` right now.
pub fn claude_vars(paths: &Paths) -> Result<Value, String> {
    Claude::new(paths).vars()
}

fn tail(file: &Path, bytes: u64) -> String {
    let read = || -> std::io::Result<Vec<u8>> {
        let mut file = fs::File::open(file)?;
        let size = file.metadata()?.len();
        file.seek(SeekFrom::Start(size.saturating_sub(bytes)))?;
        let mut buf = Vec::new();
        file.take(bytes).read_to_end(&mut buf)?;
        Ok(buf)
    };
    String::from_utf8_lossy(&read().unwrap_or_default()).into_owned()
}

fn ms(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or_default()
}

fn now_ms() -> u64 {
    ms(SystemTime::now())
}

fn modified_ms(file: &Path) -> u64 {
    fs::metadata(file).and_then(|meta| meta.modified()).map(ms).unwrap_or_default()
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => Map::new(),
    }
}

fn enabled_patch(on: bool) -> Map<String, Value> {
    object(json!({ "enabled": on }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(name: &str) -> Paths {
        let root = std::env::temp_dir().join(format!("configy-presence-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let paths = Paths {
            home: root.join("home"),
            roaming: root.join("roaming"),
            local: root.join("local"),
            temp: root.join("temp"),
            own: root.join("own"),
        };
        for dir in [paths.home.join(".gemini-rpc"), paths.roaming.join("claude-rpc")] {
            fs::create_dir_all(dir).unwrap();
        }
        paths
    }

    #[test]
    fn restore_brings_back_the_first_config_but_not_the_switch() {
        let paths = paths("restore");
        let file = paths.home.join(".gemini-rpc/config.json");
        fs::write(&file, r#"{"clientId":"1","statusText":"Gemini"}"#).unwrap();
        save(&paths, Id::Gemini, &object(json!({"statusText":"Hi","showWork":false}))).unwrap();
        save(&paths, Id::Gemini, &object(json!({"statusText":"Again"}))).unwrap();
        config_file::patch(&file, &enabled_patch(false)).unwrap();

        restore_original(&paths, Id::Gemini).unwrap();
        assert_eq!(
            Value::Object(config_file::read(&file).unwrap()),
            json!({"clientId":"1","statusText":"Gemini","enabled":false})
        );
    }

    #[test]
    fn claude_config_is_saved_to_the_claude_apps_copy_too() {
        let paths = paths("mirror");
        let main = paths.roaming.join("claude-rpc/config.json");
        let copy = paths.local.join("Packages/Claude_abc/LocalCache/Roaming/claude-rpc/config.json");
        fs::write(&main, r#"{"clientId":"1"}"#).unwrap();
        save(&paths, Id::Claude, &object(json!({"showElapsed":false}))).unwrap();
        assert!(!copy.exists(), "no copy is created where there was none");

        fs::create_dir_all(copy.parent().unwrap()).unwrap();
        fs::write(&copy, r#"{"clientId":"1","own":true}"#).unwrap();
        save(&paths, Id::Claude, &object(json!({"activityType":3}))).unwrap();
        assert_eq!(config_file::read(&main).unwrap()["activityType"], 3);
        assert_eq!(
            Value::Object(config_file::read(&copy).unwrap()),
            json!({"clientId":"1","own":true,"activityType":3})
        );
    }

    #[test]
    fn missing_scripts_are_reported_not_errors() {
        assert!(list(&paths("missing")).iter().all(|p| p.status == Status::NotInstalled));
    }

    #[test]
    fn the_switch_cannot_be_changed_through_save() {
        assert!(save(&paths("switch"), Id::Gemini, &enabled_patch(false)).is_err());
    }
}
