use crate::{lang, settings_window, titlebar, tray};
use auto_launch::{AutoLaunch, AutoLaunchBuilder, WindowsEnableMode};
use std::error::Error;
use tauri::{AppHandle, Manager, Theme};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Not in debug builds: it would register the debug exe over the installed one.
pub const CAN_AUTOSTART: bool = !cfg!(debug_assertions);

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

/// Content of a file of the config folder.
pub fn read(app: &AppHandle, name: &str) -> Option<String> {
    let value = std::fs::read_to_string(app.path().app_config_dir().ok()?.join(name)).ok()?;
    Some(value.trim().to_owned())
}

/// `None` removes the file.
pub fn write(app: &AppHandle, name: &str, value: Option<&str>) -> Result<()> {
    let dir = app.path().app_config_dir()?;
    let file = dir.join(name);
    if let Some(value) = value {
        std::fs::create_dir_all(dir)?;
        std::fs::write(file, value)?;
    } else if file.exists() {
        std::fs::remove_file(file)?;
    }
    Ok(())
}

fn is_marked(app: &AppHandle, name: &str) -> bool {
    read(app, name).is_some()
}

fn toggle_marker(app: &AppHandle, name: &str) -> Result<()> {
    write(app, name, (!is_marked(app, name)).then_some(""))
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
/// In percent.
const ZOOM: &str = "zoom";

pub fn theme(app: &AppHandle) -> Option<Theme> {
    match read(app, THEME)?.as_str() {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None,
    }
}

/// Changes the theme of the whole app and remembers it. `None` follows Windows.
/// Not of a single window: the webviews share one color scheme, a new one would bring back the one of Windows.
pub fn set_theme(app: &AppHandle, theme: Option<Theme>) {
    app.set_theme(theme);
    if let Err(e) = write(app, THEME, theme.map(|theme| theme.to_string()).as_deref()) {
        eprintln!("cannot save the theme: {e}");
    }
    show_state(app);
}

pub fn language(app: &AppHandle) -> Option<String> {
    read(app, LANGUAGE).filter(|code| lang::exists(code))
}

/// `None` follows Windows.
pub fn set_language(app: &AppHandle, code: Option<&str>) {
    lang::select(code);
    if let Err(e) = write(app, LANGUAGE, code) {
        eprintln!("cannot save the language: {e}");
    }
    titlebar::refresh(app);
    show_state(app);
}

/// Minutes without a new notification from a conversation after one. 0 when the option is off.
pub fn notification_pause(app: &AppHandle) -> u64 {
    read(app, NOTIFICATION_PAUSE).and_then(|minutes| minutes.parse().ok()).filter(|minutes| *minutes <= 60).unwrap_or(0)
}

pub fn set_notification_pause(app: &AppHandle, minutes: &str) {
    if let Err(e) = write(app, NOTIFICATION_PAUSE, (minutes != "0").then_some(minutes)) {
        eprintln!("cannot save the notification pause: {e}");
    }
    show_state(app);
}

/// Zoom of WhatsApp, in percent.
pub fn zoom(app: &AppHandle) -> u32 {
    read(app, ZOOM).and_then(|percent| percent.parse().ok()).filter(|percent| (50..=200).contains(percent)).unwrap_or(100)
}

pub fn set_zoom(app: &AppHandle, percent: &str) {
    if let Err(e) = write(app, ZOOM, (percent != "100").then_some(percent)) {
        eprintln!("cannot save the zoom: {e}");
    }
    apply_zoom(app);
    show_state(app);
}

pub fn apply_zoom(app: &AppHandle) {
    if let Some(whatsapp) = app.get_webview("main")
        && let Err(e) = whatsapp.set_zoom(f64::from(zoom(app)) / 100.0)
    {
        eprintln!("cannot zoom: {e}");
    }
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
