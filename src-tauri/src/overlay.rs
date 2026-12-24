//! Small window above the clock for the updates. `run` does what its buttons ask.

use crate::lang::{self, t_with};
use crate::{ui, updates};
use serde_json::{Value, json};
use std::sync::Mutex;
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, WebviewWindowBuilder};

pub const LABEL: &str = "overlay";
/// Logical size, with the 12 px the page keeps around the box for its shadow.
const SIZE: (f64, f64) = (404.0, 124.0);

static LAST: Mutex<Option<Value>> = Mutex::new(None);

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
        let mut state = lang::state();
        state["overlay"] = json!({ "text": text, "progress": progress, "actions": actions, "closes": closes });
        state
    }
}

/// Shows `message`, in the overlay already open if there is one. Never call it on the main thread: building a window there can deadlock.
pub fn show(app: &AppHandle, message: Message) {
    let state = message.state();
    *LAST.lock().unwrap() = Some(state.clone());
    let shown = match app.get_webview_window(LABEL) {
        Some(window) => ui::set_state(window.as_ref(), state),
        None => build(app),
    };
    if let Err(e) = shown {
        eprintln!("cannot show the overlay: {e}");
    }
}

fn build(app: &AppHandle) -> tauri::Result<()> {
    let mut builder = WebviewWindowBuilder::new(app, LABEL, ui::page(LABEL))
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
        .on_navigation(ui::on_action(app, run))
        // The messages sent before the page was ready are lost: the last one again.
        .on_page_load(|window, page| {
            if page.event() == PageLoadEvent::Finished
                && let Some(state) = LAST.lock().unwrap().clone()
                && let Err(e) = ui::set_state(window.as_ref(), state)
            {
                eprintln!("cannot fill the overlay: {e}");
            }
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

fn run(app: &AppHandle, action: &str) -> tauri::Result<()> {
    match (action, app.get_webview_window(LABEL)) {
        ("install", _) => updates::install(app),
        ("close", Some(window)) => window.destroy()?,
        _ => {}
    }
    Ok(())
}
