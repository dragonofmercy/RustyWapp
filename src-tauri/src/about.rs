//! "About" window, modal: the main window is disabled while it is open. Its page is local and has no access to the app: its buttons are links caught here.

use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub const LABEL: &str = "about";
const REPOSITORY: &str = "https://github.com/dragonofmercy/RustyWapp";
const RELEASES: &str = "https://github.com/dragonofmercy/RustyWapp/releases";

/// Never call it on the main thread: building a window there can deadlock.
pub fn show(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        return window.set_focus();
    }
    let Some(main) = app.get_window("main") else { return Ok(()) };
    let handle = app.clone();
    let about = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("about.html".into()))
        .title("About RustyWapp")
        .inner_size(360.0, 330.0)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .skip_taskbar(true)
        // Stays above the main window.
        .owner_raw(main.hwnd()?)
        // Shown once the page is there: no white flash.
        .visible(false)
        .initialization_script(format!("window.version = \"{}\";", app.package_info().version))
        .on_navigation(move |url| {
            match url.path() {
                "/github" => open_link(REPOSITORY),
                "/releases" => open_link(RELEASES),
                "/close" => close(&handle),
                _ => return true,
            }
            false
        })
        .on_page_load(|window, page| {
            if page.event() == PageLoadEvent::Finished {
                // Only now: a page that fails to load must not leave the app locked.
                enable_main(window.app_handle(), false);
                let _ = window.show();
                let _ = window.set_focus();
            }
        })
        .build()?;
    let handle = app.clone();
    about.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { .. } = event {
            enable_main(&handle, true);
        }
    });
    let (origin, outer, size) = (main.outer_position()?, main.outer_size()?, about.outer_size()?);
    let center = |start: i32, outer: u32, size: u32| start + (outer as i32 - size as i32) / 2;
    about.set_position(PhysicalPosition::new(center(origin.x, outer.width, size.width), center(origin.y, outer.height, size.height)))
}

fn open_link(url: &str) {
    if let Err(e) = open::that_detached(url) {
        eprintln!("cannot open link: {e}");
    }
}

/// To enable before the "About" window goes away: Windows would give the focus to another app instead of a disabled window.
fn enable_main(app: &AppHandle, on: bool) {
    if let Some(main) = app.get_window("main")
        && let Err(e) = main.set_enabled(on)
    {
        eprintln!("cannot enable or disable the window: {e}");
    }
}

/// On another thread: it is called from an event of the webview it destroys.
fn close(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Some(window) = app.get_webview_window(LABEL) {
            enable_main(&app, true);
            let _ = window.destroy();
        }
    });
}
