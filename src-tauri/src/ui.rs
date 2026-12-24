//! The local pages (`src-ui`): one Vue app, whose view is chosen by the hash. Rust sends them their state, nothing else.

use serde_json::Value;
use std::path::PathBuf;
use tauri::{Webview, WebviewUrl};

pub fn page(view: &str) -> WebviewUrl {
    WebviewUrl::App(PathBuf::from(format!("index.html#{view}")))
}

/// Merges `changes` into the state of the page (state.ts). Before the page is loaded, does nothing.
pub fn set_state(webview: &Webview, changes: Value) -> tauri::Result<()> {
    webview.eval(format!("window.setState?.({changes})"))
}
