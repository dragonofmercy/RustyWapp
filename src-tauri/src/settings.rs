use crate::{lang, settings_window, titlebar, tray};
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

/// Empty files: what they name is on when they exist.
const START_MINIMIZED: &str = "start-minimized";
/// The option is the opposite, on by default.
const QUIT_ON_CLOSE: &str = "quit-on-close";

fn marker(app: &AppHandle, name: &str) -> Result<PathBuf> {
    Ok(app.path().app_config_dir()?.join(name))
}

fn is_marked(app: &AppHandle, name: &str) -> bool {
    marker(app, name).is_ok_and(|p| p.exists())
}

fn toggle_marker(app: &AppHandle, name: &str) -> Result<()> {
    let marker = marker(app, name)?;
    if marker.exists() {
        std::fs::remove_file(marker)?;
    } else {
        std::fs::create_dir_all(marker.parent().ok_or("no config dir")?)?;
        std::fs::write(marker, "")?;
    }
    Ok(())
}

pub fn start_minimized(app: &AppHandle) -> bool {
    is_marked(app, START_MINIMIZED)
}

/// Whether closing the window leaves the app running in the tray.
pub fn close_to_tray(app: &AppHandle) -> bool {
    !is_marked(app, QUIT_ON_CLOSE)
}

/// Files with a chosen value. Without the first two, the app follows Windows.
const THEME: &str = "theme";
const LANGUAGE: &str = "language";
/// In minutes.
const NOTIFICATION_PAUSE: &str = "notification-pause";

fn choice(app: &AppHandle, name: &str) -> Option<String> {
    let value = std::fs::read_to_string(marker(app, name).ok()?).ok()?;
    Some(value.trim().to_owned())
}

fn save_choice(app: &AppHandle, name: &str, value: Option<&str>) -> Result<()> {
    let file = marker(app, name)?;
    if let Some(value) = value {
        std::fs::create_dir_all(file.parent().ok_or("no config dir")?)?;
        std::fs::write(file, value)?;
    } else if file.exists() {
        std::fs::remove_file(file)?;
    }
    Ok(())
}

pub fn theme(app: &AppHandle) -> Option<Theme> {
    match choice(app, THEME)?.as_str() {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None,
    }
}

/// Changes the theme of the whole app and remembers it. `None` follows Windows.
/// Not of a single window: the webviews share one color scheme, a new one would bring back the one of Windows.
pub fn set_theme(app: &AppHandle, theme: Option<Theme>) {
    app.set_theme(theme);
    if let Err(e) = save_choice(app, THEME, theme.map(|theme| theme.to_string()).as_deref()) {
        eprintln!("cannot save the theme: {e}");
    }
}

pub fn language(app: &AppHandle) -> Option<String> {
    choice(app, LANGUAGE).filter(|code| lang::exists(code))
}

/// `None` follows Windows.
pub fn set_language(app: &AppHandle, code: Option<&str>) {
    lang::select(code);
    if let Err(e) = save_choice(app, LANGUAGE, code) {
        eprintln!("cannot save the language: {e}");
    }
    titlebar::translate(app);
    show_state(app);
}

/// Minutes without a new notification from a conversation after one. 0 when the option is off.
pub fn notification_pause(app: &AppHandle) -> u64 {
    choice(app, NOTIFICATION_PAUSE).and_then(|minutes| minutes.parse().ok()).filter(|minutes| *minutes <= 60).unwrap_or(0)
}

pub fn set_notification_pause(app: &AppHandle, minutes: &str) {
    if let Err(e) = save_choice(app, NOTIFICATION_PAUSE, (minutes != "0").then_some(minutes)) {
        eprintln!("cannot save the notification pause: {e}");
    }
    show_state(app);
}

pub fn toggle_autostart(app: &AppHandle) {
    if let Err(e) = set_autostart(!autostart()) {
        eprintln!("cannot change autostart: {e}");
    }
    show_state(app);
}

pub fn toggle_start_minimized(app: &AppHandle) {
    if let Err(e) = toggle_marker(app, START_MINIMIZED) {
        eprintln!("cannot change start minimized: {e}");
    }
    show_state(app);
}

pub fn toggle_close_to_tray(app: &AppHandle) {
    if let Err(e) = toggle_marker(app, QUIT_ON_CLOSE) {
        eprintln!("cannot change close to tray: {e}");
    }
    show_state(app);
}

/// Everywhere the options show, from their real state: the change may have failed.
fn show_state(app: &AppHandle) {
    tray::refresh(app);
    settings_window::refresh(app);
}
