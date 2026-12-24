use crate::{settings_window, tray};
use auto_launch::{AutoLaunch, AutoLaunchBuilder, WindowsEnableMode};
use std::error::Error;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, Theme};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Per-user Run entry with a quoted exe path, so a path containing spaces still launches.
fn autolaunch() -> Result<AutoLaunch> {
    let exe = std::env::current_exe()?;
    Ok(AutoLaunchBuilder::new()
        .set_app_name("RustyWapp")
        .set_app_path(&format!("\"{}\"", exe.display()))
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()?)
}

pub fn autostart() -> bool {
    autolaunch().is_ok_and(|a| a.is_enabled().unwrap_or(false))
}

fn set_autostart(on: bool) -> Result<()> {
    let launch = autolaunch()?;
    Ok(if on { launch.enable() } else { launch.disable() }?)
}

/// The option is on when this empty file exists.
fn minimized_marker(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_config_dir()?.join("start-minimized"))
}

pub fn start_minimized(app: &AppHandle) -> bool {
    minimized_marker(app).is_ok_and(|p| p.exists())
}

fn set_start_minimized(app: &AppHandle, on: bool) -> Result<()> {
    let marker = minimized_marker(app)?;
    if on {
        std::fs::create_dir_all(marker.parent().ok_or("no config dir")?)?;
        std::fs::write(marker, "")?;
    } else if marker.exists() {
        std::fs::remove_file(marker)?;
    }
    Ok(())
}

/// Holds "dark" or "light". Without it, the app follows Windows.
fn theme_file(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_config_dir()?.join("theme"))
}

pub fn theme(app: &AppHandle) -> Option<Theme> {
    match std::fs::read_to_string(theme_file(app).ok()?).ok()?.trim() {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None,
    }
}

/// Changes the theme of the whole app and remembers it. `None` follows Windows.
/// Not of a single window: the webviews share one color scheme, a new one would bring back the one of Windows.
pub fn set_theme(app: &AppHandle, theme: Option<Theme>) {
    app.set_theme(theme);
    if let Err(e) = save_theme(app, theme) {
        eprintln!("cannot save the theme: {e}");
    }
}

fn save_theme(app: &AppHandle, theme: Option<Theme>) -> Result<()> {
    let file = theme_file(app)?;
    if let Some(theme) = theme {
        std::fs::create_dir_all(file.parent().ok_or("no config dir")?)?;
        std::fs::write(file, theme.to_string())?;
    } else if file.exists() {
        std::fs::remove_file(file)?;
    }
    Ok(())
}

pub fn toggle_autostart(app: &AppHandle) {
    if let Err(e) = set_autostart(!autostart()) {
        eprintln!("cannot change autostart: {e}");
    }
    show_state(app);
}

pub fn toggle_start_minimized(app: &AppHandle) {
    if let Err(e) = set_start_minimized(app, !start_minimized(app)) {
        eprintln!("cannot change start minimized: {e}");
    }
    show_state(app);
}

/// Everywhere the options show, from their real state: the change may have failed.
fn show_state(app: &AppHandle) {
    tray::refresh(app);
    settings_window::refresh(app);
}
