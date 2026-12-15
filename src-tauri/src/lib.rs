mod config_file;
pub mod mcp;
mod presence;
mod process;
mod settings;

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use presence::{Id, Paths, Presence};
use serde_json::{Map, Value};
use settings::{Settings, Theme};
use tauri::{Manager, State, WebviewWindow};

struct AppState {
    paths: Arc<Paths>,
    settings: Mutex<Settings>,
    settings_file: PathBuf,
}

/// Run blocking work off the UI thread.
async fn blocking<T: Send + 'static>(
    state: &AppState,
    work: impl FnOnce(&Paths) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || work(&paths)).await.map_err(|err| err.to_string())?
}

/// The same, for work that changes something: one change at a time.
async fn changing<T: Send + 'static>(
    state: &AppState,
    work: impl FnOnce(&Paths) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    blocking(state, move |paths| presence::exclusive(paths, || work(paths))).await
}

#[tauri::command]
async fn list_presences(state: State<'_, AppState>) -> Result<Vec<Presence>, String> {
    blocking(&state, |paths| Ok(presence::list(paths))).await
}

#[tauri::command]
async fn set_enabled(state: State<'_, AppState>, id: Id, enabled: bool) -> Result<(), String> {
    changing(&state, move |paths| presence::set_enabled(paths, id, enabled)).await
}

#[tauri::command]
async fn restart_presence(state: State<'_, AppState>, id: Id) -> Result<(), String> {
    changing(&state, move |paths| presence::restart(paths, id)).await
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>, id: Id) -> Result<Value, String> {
    blocking(&state, move |paths| presence::config(paths, id)).await
}

#[tauri::command]
async fn save_config(state: State<'_, AppState>, id: Id, patch: Map<String, Value>) -> Result<(), String> {
    changing(&state, move |paths| presence::save(paths, id, &patch)).await
}

#[tauri::command]
async fn restore_original(state: State<'_, AppState>, id: Id) -> Result<(), String> {
    changing(&state, move |paths| presence::restore_original(paths, id)).await
}

#[tauri::command]
async fn read_log(state: State<'_, AppState>, id: Id) -> Result<String, String> {
    blocking(&state, move |paths| Ok(presence::log(paths, id))).await
}

#[tauri::command]
async fn claude_vars(state: State<'_, AppState>) -> Result<Value, String> {
    blocking(&state, presence::claude_vars).await
}

/// Where the MCP server is. It's installed next to the app.
#[tauri::command]
fn mcp_server() -> Option<PathBuf> {
    std::env::current_exe().ok().map(|exe| exe.with_file_name("configy-mcp.exe")).filter(|exe| exe.is_file())
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().expect("settings lock").clone()
}

#[tauri::command]
fn set_theme(window: WebviewWindow, state: State<'_, AppState>, theme: Theme) -> Result<(), String> {
    let mut settings = state.settings.lock().expect("settings lock");
    let next = Settings { theme };
    next.save(&state.settings_file).map_err(|err| format!("Couldn't save the settings ({err})."))?;
    *settings = next;
    apply_theme(&window, theme);
    Ok(())
}

fn apply_theme(window: &WebviewWindow, theme: Theme) {
    let _ = window.set_theme(match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    });
}

pub fn run() {
    tauri::Builder::default()
        // Registered first: a second launch focuses the window that is already open.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            let own = app.path().app_config_dir()?;
            let settings_file = own.join("settings.json");
            let settings = Settings::load(&settings_file);
            if let Some(window) = app.get_webview_window("main") {
                apply_theme(&window, settings.theme);
            }
            app.manage(AppState {
                paths: Arc::new(Paths {
                    home: app.path().home_dir()?,
                    roaming: app.path().data_dir()?,
                    local: app.path().local_data_dir()?,
                    temp: std::env::temp_dir(),
                    own,
                }),
                settings: Mutex::new(settings),
                settings_file,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_presences,
            set_enabled,
            restart_presence,
            get_config,
            save_config,
            restore_original,
            read_log,
            claude_vars,
            mcp_server,
            get_settings,
            set_theme
        ])
        .run(tauri::generate_context!())
        .expect("error while running Configy");
}
