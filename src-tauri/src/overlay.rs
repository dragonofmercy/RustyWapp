//! Small window above the clock for the updates. Its page is local and has no access to the app: its links are caught here.

use crate::lang::{t, t_with};
use crate::updates;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "overlay";
/// Logical size, with the 12 px the page keeps around the box for its shadow.
const SIZE: (f64, f64) = (404.0, 124.0);

pub enum Message<'a> {
    Available(&'a str),
    /// Percentage.
    Downloading(u64),
    /// Closes by itself.
    Info(&'a str),
}

impl Message<'_> {
    fn state(&self) -> Value {
        let (text, progress, actions, closes) = match self {
            Message::Available(version) => (t_with("update_available", version), None, true, false),
            Message::Downloading(percent) => (t_with("update_downloading", percent), Some(percent), false, false),
            Message::Info(text) => (text.to_string(), None, false, true),
        };
        json!({ "text": text, "progress": progress, "actions": actions, "closes": closes, "later": t("later"), "install": t("install") })
    }
}

/// Shows `message`, in the overlay already open if there is one. Never call it on the main thread: building a window there can deadlock.
pub fn show(app: &AppHandle, message: Message) {
    let state = message.state();
    let shown = match app.get_webview_window(LABEL) {
        Some(window) => window.eval(format!("render({state})")),
        None => build(app, &state),
    };
    if let Err(e) = shown {
        eprintln!("cannot show the overlay: {e}");
    }
}

fn build(app: &AppHandle, state: &Value) -> tauri::Result<()> {
    let handle = app.clone();
    let mut builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("overlay.html".into()))
        .title("RustyWapp update")
        .inner_size(SIZE.0, SIZE.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        // Must not take the keyboard from what the user is typing in.
        .focused(false)
        .initialization_script(format!("window.initialState = {state};"))
        .on_navigation(move |url| {
            match url.path() {
                "/install" => updates::install(&handle),
                "/close" => close(&handle),
                _ => return true,
            }
            false
        });
    if let Some(monitor) = app.primary_monitor()? {
        let (area, scale) = (monitor.work_area(), monitor.scale_factor());
        let right = (area.position.x as f64 + area.size.width as f64) / scale;
        let bottom = (area.position.y as f64 + area.size.height as f64) / scale;
        builder = builder.position(right - SIZE.0, bottom - SIZE.1);
    }
    builder.build()?;
    Ok(())
}

/// On another thread: it is called from an event of the webview it destroys.
fn close(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Some(window) = app.get_webview_window(LABEL) {
            let _ = window.destroy();
        }
    });
}
