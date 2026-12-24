// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod notify;
mod overlay;
mod settings;
mod tray;
mod updates;

use tauri::webview::NewWindowResponse;
use tauri::{Manager, Url, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

/// Not VISIBLE: it would show the window when starting minimized.
const WINDOW_STATE: StateFlags = StateFlags::POSITION.union(StateFlags::SIZE).union(StateFlags::MAXIMIZED);

/// Links to other sites go to the default browser; WhatsApp's own popups (calls, blob:, about:blank) stay in the app.
fn is_external(url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => url.host_str() != Some("web.whatsapp.com"),
        "mailto" => true,
        _ => false,
    }
}

fn main() {
    tauri::Builder::default()
        // Must be the first plugin: a second launch only shows this instance's window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_window(app)))
        .plugin(tauri_plugin_window_state::Builder::new().with_state_flags(WINDOW_STATE).with_denylist(&[overlay::LABEL]).build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle();
            tray::create(handle)?;
            // Built hidden even when minimized: the page must run to receive messages.
            let window = WebviewWindowBuilder::from_config(handle, &app.config().app.windows[0])?
                .on_new_window(|url, _| {
                    if !is_external(&url) {
                        return NewWindowResponse::Allow;
                    }
                    if let Err(e) = open::that_detached(url.as_str()) {
                        eprintln!("cannot open link: {e}");
                    }
                    NewWindowResponse::Deny
                })
                .build()?;
            notify::attach(&window)?;
            if !settings::start_minimized(handle) {
                tray::show_window(handle);
            }
            updates::start(handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                // Hidden, not destroyed: the page keeps receiving messages. "Quit" in the tray exits.
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    let _ = window.hide();
                }
                WindowEvent::Focused(false) => {}
                _ => return,
            }
            // The plugin only writes its file on exit, which a Windows shutdown skips.
            if let Err(e) = window.app_handle().save_window_state(WINDOW_STATE) {
                eprintln!("cannot save the window state: {e}");
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                notify::clear(&app.config().identifier);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_other_sites_open_in_the_browser() {
        let external = |u: &str| is_external(&u.parse().unwrap());
        assert!(external("https://example.com/"));
        assert!(external("https://web.whatsapp.com.example.com/"));
        assert!(external("mailto:user@example.com"));
        assert!(!external("https://web.whatsapp.com/call"));
        assert!(!external("about:blank"));
        // Never handed to the shell.
        assert!(!external("file:///C:/Windows/System32/calc.exe"));
    }
}
