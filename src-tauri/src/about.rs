//! "About" window. Its page is local and has no access to the app: its buttons are links caught here.

use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "about";
const REPOSITORY: &str = "https://github.com/dragonofmercy/RustyWapp";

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
                "/github" => {
                    if let Err(e) = open::that_detached(REPOSITORY) {
                        eprintln!("cannot open link: {e}");
                    }
                }
                "/close" => close(&handle),
                _ => return true,
            }
            false
        })
        .on_page_load(|window, page| {
            if page.event() == PageLoadEvent::Finished {
                let _ = window.show();
                let _ = window.set_focus();
            }
        })
        .build()?;
    let (origin, outer, size) = (main.outer_position()?, main.outer_size()?, about.outer_size()?);
    let center = |start: i32, outer: u32, size: u32| start + (outer as i32 - size as i32) / 2;
    about.set_position(PhysicalPosition::new(center(origin.x, outer.width, size.width), center(origin.y, outer.height, size.height)))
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
