//! Finding Node, running it without a console window, and checking pids.

use std::{
    ffi::OsStr,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const STILL_ACTIVE: u32 = 259;

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn CloseHandle(handle: isize) -> i32;
    fn GetExitCodeProcess(handle: isize, code: *mut u32) -> i32;
    fn QueryFullProcessImageNameW(handle: isize, flags: u32, name: *mut u16, size: *mut u32) -> i32;
}

/// True when `pid` is alive and really is Node. Windows reuses pids, so an old
/// pid file can point at an unrelated program.
pub fn is_node(pid: u32) -> bool {
    let mut name = [0u16; 1024];
    let mut len = name.len() as u32;
    let mut code = 0u32;
    // SAFETY: the buffers outlive the calls, `len` is the buffer's length, and
    // the handle is checked before use and closed once.
    let alive = unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle == 0 {
            return false;
        }
        let ok = GetExitCodeProcess(handle, &mut code) != 0
            && code == STILL_ACTIVE
            && QueryFullProcessImageNameW(handle, 0, name.as_mut_ptr(), &mut len) != 0;
        CloseHandle(handle);
        ok
    };
    alive && String::from_utf16_lossy(&name[..len as usize]).to_lowercase().ends_with("\\node.exe")
}

pub fn pid_in(file: &Path) -> Option<u32> {
    std::fs::read_to_string(file).ok()?.trim().parse().ok().filter(|pid| is_node(*pid))
}

/// Wait until `done` is true. False when it never was.
pub fn wait_until(limit: Duration, done: impl Fn() -> bool) -> bool {
    let end = Instant::now() + limit;
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        thread::sleep(Duration::from_millis(100));
    }
}

fn node() -> Option<PathBuf> {
    let on_path = std::env::var_os("PATH")
        .and_then(|path| std::env::split_paths(&path).map(|dir| dir.join("node.exe")).find(|exe| exe.is_file()));
    on_path.or_else(|| Some(PathBuf::from(r"C:\Program Files\nodejs\node.exe")).filter(|exe| exe.is_file()))
}

/// Run a Node command to the end and return what it printed.
pub fn run_node(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<String, String> {
    let node = node().ok_or("Node.js wasn't found. The presence scripts need it.")?;
    let out = Command::new(node)
        .args(args)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|err| format!("Couldn't run Node.js ({err})."))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(format!("Node.js reported an error: {}", err.trim().lines().last().unwrap_or("unknown")))
}

/// Start a command, hidden, as a child of Windows' WMI service instead of ours.
pub fn start_outside(command: &str) -> Result<(), String> {
    const SCRIPT: &str = "$s = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ShowWindow=[uint16]0}; \
        $r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create \
        -Arguments @{CommandLine=$env:CONFIGY_COMMAND; ProcessStartupInformation=$s}; exit $r.ReturnValue";
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .env("CONFIGY_COMMAND", command)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|err| format!("Couldn't run PowerShell ({err})."))?;
    if out.status.success() {
        return Ok(());
    }
    Err(format!("Couldn't start Configy's helper. {}", String::from_utf8_lossy(&out.stderr).trim()))
}

/// Start a `.vbs` launcher, the same one Windows runs at sign-in.
pub fn run_launcher(script: &Path) -> Result<(), String> {
    Command::new("wscript.exe")
        .arg(script)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(drop)
        .map_err(|err| format!("Couldn't start {} ({err}).", script.display()))
}
