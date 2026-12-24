// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod lang;
mod notify;
mod overlay;
mod placement;
mod settings;
mod settings_window;
mod titlebar;
mod tray;
mod ui;
mod updates;

use tauri::webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::window::WindowBuilder;
use tauri::{Manager, Url, WindowEvent};

/// Links to other sites go to the default browser; WhatsApp's own popups (calls, blob:, about:blank) stay in the app.
fn is_external(url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => url.host_str() != Some("web.whatsapp.com"),
        "mailto" => true,
        _ => false,
    }
}

fn open_link(url: &str) {
    if let Err(e) = open::that_detached(url) {
        eprintln!("cannot open link: {e}");
    }
}

fn main() {
    tauri::Builder::default()
        // Must be the first plugin: a second launch only shows this instance's window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_window(app)))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle();
            lang::select(settings::language(handle).as_deref());
            tray::create(handle)?;
            handle.set_theme(settings::theme(handle));
            // Built hidden even when minimized: the page must run to receive messages.
            let config = &app.config().app.windows[0];
            let window = WindowBuilder::from_config(handle, config)?.build()?;
            placement::set_min_size(&window)?;
            placement::restore(&window);
            let whatsapp = WebviewBuilder::from_config(config)
                .on_new_window(|url, _| {
                    if !is_external(&url) {
                        return NewWindowResponse::Allow;
                    }
                    open_link(url.as_str());
                    NewWindowResponse::Deny
                })
                // There is no way back to WhatsApp from another site.
                .on_navigation(|url| {
                    if is_external(url) {
                        open_link(url.as_str());
                        return false;
                    }
                    true
                })
                .on_page_load(|_, page| {
                    if page.event() == PageLoadEvent::Started {
                        notify::close_all();
                    }
                });
            notify::attach(&titlebar::build(&window, whatsapp)?)?;
            settings::apply_zoom(handle);
            if settings::start_minimized(handle) {
                tray::save_memory(handle, true);
            } else {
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
                // Hidden, not destroyed: the page keeps receiving messages.
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    if settings::close_to_tray(window.app_handle()) {
                        let _ = window.hide();
                        tray::save_memory(window.app_handle(), true);
                    } else {
                        window.app_handle().exit(0);
                    }
                }
                WindowEvent::Focused(false) => {}
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => return titlebar::layout(window),
                _ => return,
            }
            // Not only on exit, which a Windows shutdown skips.
            placement::save(window);
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                notify::clear(&app.config().identifier);
                if let Some(window) = app.get_window("main") {
                    placement::save(&window);
                }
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
