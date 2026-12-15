//! The Gemini and Antigravity presences: our own Node scripts.
//!
//! `enabled: false` in config.json makes the script clear its card and exit,
//! and exit again whenever its sign-in task starts it, so off stays off.

use std::{path::PathBuf, time::Duration};

use serde_json::Value;

use super::{enabled_patch, now_ms, State, Status, NOT_RUNNING};
use crate::{config_file, process};

pub struct Script {
    dir: PathBuf,
    launcher: &'static str,
}

impl Script {
    pub fn new(dir: PathBuf, launcher: &'static str) -> Self {
        Self { dir, launcher }
    }

    pub fn config(&self) -> PathBuf {
        self.dir.join("config.json")
    }

    pub fn log(&self) -> PathBuf {
        self.dir.join("presence.log")
    }

    fn main(&self) -> PathBuf {
        self.dir.join("presence.js")
    }

    fn running(&self) -> bool {
        process::pid_in(&self.dir.join("presence.pid")).is_some()
    }

    pub fn state(&self) -> State {
        if !self.main().is_file() {
            return State::new(false, Status::NotInstalled, Value::Null);
        }
        let state = config_file::read(&self.dir.join("state.json")).unwrap_or_default();
        let data = state.get("data").cloned().unwrap_or_default();
        let config = match config_file::read(&self.config()) {
            Ok(config) => config,
            Err(err) => return State::error(self.running(), err, data),
        };
        if config.get("enabled") == Some(&Value::Bool(false)) {
            return State::new(false, Status::Off, data);
        }
        if !self.running() {
            return State::error(true, NOT_RUNNING, data);
        }
        if let Some(problem) = state.get("error").and_then(Value::as_str).filter(|e| !e.is_empty()) {
            return State::error(true, problem, data);
        }
        let flag = |key: &str| state.get(key).and_then(Value::as_bool).unwrap_or(false);
        // Rewritten every 5 seconds or so; anything much older is left over.
        let fresh = state.get("ts").and_then(Value::as_u64).is_some_and(|ts| now_ms().saturating_sub(ts) < 30_000);
        let status = if fresh && flag("showing") {
            Status::Showing
        } else if flag("open") {
            Status::Waiting
        } else {
            Status::AppClosed
        };
        State::new(true, status, data)
    }

    pub fn set_enabled(&self, on: bool) -> Result<(), String> {
        if !self.main().is_file() {
            return Err(format!("{} isn't there.", self.main().display()));
        }
        config_file::patch(&self.config(), &enabled_patch(on))?;
        if on {
            return self.start();
        }
        // It notices the change by itself and clears its card on the way out.
        if process::wait_until(Duration::from_secs(4), || !self.running()) {
            Ok(())
        } else {
            self.stop()
        }
    }

    pub fn restart(&self) -> Result<(), String> {
        self.stop()?;
        self.start()
    }

    fn stop(&self) -> Result<(), String> {
        process::run_node([self.main().into_os_string(), "stop".into()])?;
        if process::wait_until(Duration::from_secs(3), || !self.running()) {
            Ok(())
        } else {
            Err("It didn't stop. Check the log.".into())
        }
    }

    fn start(&self) -> Result<(), String> {
        // A copy that was just switched off may still be on its way out.
        if !process::wait_until(Duration::from_millis(1200), || !self.running()) {
            return Ok(());
        }
        process::run_launcher(&self.dir.join(self.launcher))?;
        if process::wait_until(Duration::from_secs(8), || self.running()) {
            Ok(())
        } else {
            Err("It didn't start. Check the log.".into())
        }
    }
}
