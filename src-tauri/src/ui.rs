//! The local pages (`src-ui`): one Vue app, whose view is chosen by the hash. Rust sends them their state, nothing else.

use serde_json::Value;
use std::path::PathBuf;
use tauri::{AppHandle, Url, Webview, WebviewUrl};

pub fn page(view: &str) -> WebviewUrl {
    WebviewUrl::App(PathBuf::from(format!("index.html#{view}")))
}

/// Merges `changes` into the state of the page (state.ts). Before the page is loaded, does nothing.
pub fn set_state(webview: &Webview, changes: Value) -> tauri::Result<()> {
    webview.eval(format!("window.setState?.({changes})"))
}

/// The pages have no access to the app: their buttons navigate to `/action`, which is cancelled and given to `run`.
/// On another thread: this is an event of a webview, where building a window or changing the theme can deadlock.
pub fn on_action(app: &AppHandle, run: fn(&AppHandle, &str) -> tauri::Result<()>) -> impl Fn(&Url) -> bool + Send + use<> {
    let app = app.clone();
    move |url| {
        let Some(action) = action(url).map(str::to_owned) else { return true };
        let app = app.clone();
        std::thread::spawn(move || {
            if let Err(e) = run(&app, &action) {
                eprintln!("{action} failed: {e}");
            }
        });
        false
    }
}

/// None for the page itself.
fn action(url: &Url) -> Option<&str> {
    let path = url.path().trim_start_matches('/');
    (!matches!(path, "" | "index.html")).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_page_itself_loads() {
        let action = |url: &str| action(&url.parse().unwrap()).map(str::to_owned);
        assert_eq!(action("http://tauri.localhost/index.html#settings"), None);
        assert_eq!(action("http://tauri.localhost/theme-dark").as_deref(), Some("theme-dark"));
    }
}
