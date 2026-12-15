//! The Claude presence: the `claude-rpc` npm package, used as it ships.

use std::{ffi::OsString, fs, path::PathBuf, time::Duration};

use serde_json::Value;

use super::{now_ms, tail, Paths, State, Status, NOT_RUNNING};
use crate::{config_file, process};

pub struct Claude<'a> {
    paths: &'a Paths,
}

impl<'a> Claude<'a> {
    pub fn new(paths: &'a Paths) -> Self {
        Self { paths }
    }

    fn source(&self, file: &str) -> PathBuf {
        self.paths.roaming.join(r"npm\node_modules\claude-rpc\src").join(file)
    }

    fn runtime(&self, file: &str) -> PathBuf {
        self.paths.temp.join("claude-rpc").join(file)
    }

    pub fn log(&self) -> PathBuf {
        self.runtime("daemon.log")
    }

    /// The config, plus the copy the packaged Claude desktop app keeps. Windows
    /// gives that app its own view of %APPDATA%, so a daemon it starts reads
    /// the copy instead.
    pub fn config_files(&self) -> Vec<PathBuf> {
        let mut files = vec![self.paths.roaming.join(r"claude-rpc\config.json")];
        let packages = fs::read_dir(self.paths.local.join("Packages")).into_iter().flatten().flatten();
        files.extend(
            packages
                .filter(|dir| dir.file_name().to_string_lossy().starts_with("Claude_"))
                .map(|dir| dir.path().join(r"LocalCache\Roaming\claude-rpc\config.json"))
                .filter(|file| file.is_file()),
        );
        files
    }

    /// `claude-rpc stop` leaves this marker, and every launcher respects it.
    fn stopped(&self) -> bool {
        self.paths.home.join(r".claude-rpc\stopped").exists()
    }

    fn running(&self) -> bool {
        process::pid_in(&self.runtime("daemon.pid")).is_some()
    }

    fn paused(&self) -> bool {
        config_file::read(&self.runtime("pause.json"))
            .ok()
            .and_then(|pause| pause.get("until")?.as_u64())
            .is_some_and(|until| until > now_ms())
    }

    pub fn state(&self) -> State {
        if !self.source("cli.js").is_file() {
            return State::new(false, Status::NotInstalled, Value::Null);
        }
        if self.stopped() {
            return State::new(false, Status::Off, Value::Null);
        }
        if !self.running() {
            return State::error(true, NOT_RUNNING, Value::Null);
        }
        match status_from_log(&tail(&self.log(), 16 * 1024), self.paused()) {
            Status::Error => State::error(true, "Discord isn't reachable. Is it running?", Value::Null),
            status => State::new(true, status, Value::Null),
        }
    }

    fn cli(&self, command: &str) -> Result<String, String> {
        process::run_node([self.source("cli.js").into_os_string(), command.into()])
    }

    pub fn set_enabled(&self, on: bool) -> Result<(), String> {
        self.cli(if on { "start" } else { "stop" })?;
        self.confirm(on)
    }

    pub fn restart(&self) -> Result<(), String> {
        self.cli("restart")?;
        self.confirm(true)
    }

    fn confirm(&self, on: bool) -> Result<(), String> {
        if process::wait_until(Duration::from_secs(5), || self.running() == on) {
            Ok(())
        } else {
            Err(format!("It didn't {}. Check the log.", if on { "start" } else { "stop" }))
        }
    }

    /// The file merged over claude-rpc's defaults, by claude-rpc itself.
    pub fn effective_config(&self) -> Result<Value, String> {
        config_file::read(&self.config_files()[0])?; // a clear message when it's broken
        let module = self.source("config.js").to_string_lossy().replace('\\', "/");
        let script = format!(
            "import({}).then((m) => process.stdout.write(JSON.stringify(m.loadConfig())))",
            Value::String(format!("file:///{module}"))
        );
        let args: [OsString; 2] = ["-e".into(), script.into()];
        serde_json::from_str(&process::run_node(args)?).map_err(|err| format!("Couldn't read the settings ({err})."))
    }

    pub fn vars(&self) -> Result<Value, String> {
        let mut all: Value =
            serde_json::from_str(&self.cli("vars")?).map_err(|err| format!("Couldn't read the variables ({err})."))?;
        Ok(all["live"].take())
    }
}

fn status_from_log(log: &str, paused: bool) -> Status {
    for line in log.lines().rev() {
        if line.contains("Presence updated") {
            return if paused { Status::Waiting } else { Status::Showing };
        }
        if line.contains("cleared (paused") {
            return Status::Waiting;
        }
        if line.contains("Presence cleared") {
            return Status::AppClosed;
        }
        if line.contains("Is Discord desktop running?") {
            return Status::Error;
        }
    }
    Status::AppClosed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_follows_the_last_presence_line() {
        let updated = "[t] Presence updated: Working in X | $0\n[t] state changed";
        assert_eq!(status_from_log(updated, false), Status::Showing);
        assert_eq!(status_from_log(updated, true), Status::Waiting);
        assert_eq!(status_from_log("Presence updated: a\nPresence cleared (paused)", false), Status::Waiting);
        assert_eq!(status_from_log("Presence updated: a\nPresence cleared (stale)", false), Status::AppClosed);
        assert_eq!(status_from_log("no socket. Is Discord desktop running?", false), Status::Error);
        assert_eq!(status_from_log("", false), Status::AppClosed);
    }
}
