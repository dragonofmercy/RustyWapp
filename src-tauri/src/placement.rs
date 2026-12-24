//! Remembers where the main window was. tauri-plugin-window-state only follows windows with a single webview.

use std::error::Error;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, Window};
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowPlacement, SW_HIDE, SW_SHOWMAXIMIZED, SetWindowPlacement, WINDOWPLACEMENT, WPF_RESTORETOMAXIMIZED};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Left, top, right and bottom when not maximized, then whether it is maximized.
type Saved = (i32, i32, i32, i32, bool);

fn file(app: &AppHandle) -> Result<PathBuf> {
    Ok(app.path().app_config_dir()?.join("window-placement.json"))
}

pub fn save(window: &Window) {
    if let Err(e) = try_save(window) {
        eprintln!("cannot save the window placement: {e}");
    }
}

fn try_save(window: &Window) -> Result<()> {
    let mut placement = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    unsafe { GetWindowPlacement(window.hwnd()?, &mut placement)? };
    // is_maximized: restored as maximized but not shown yet, Windows does not know.
    let maximized = placement.showCmd == SW_SHOWMAXIMIZED.0 as u32 || placement.flags.contains(WPF_RESTORETOMAXIMIZED) || window.is_maximized()?;
    let RECT { left, top, right, bottom } = placement.rcNormalPosition;
    let file = file(window.app_handle())?;
    std::fs::create_dir_all(file.parent().ok_or("no config dir")?)?;
    Ok(std::fs::write(file, serde_json::to_vec(&(left, top, right, bottom, maximized))?)?)
}

/// To call while the window is still hidden. Without a saved placement, the window keeps its default one.
pub fn restore(window: &Window) {
    let Some(saved) = file(window.app_handle()).ok().and_then(|f| std::fs::read(f).ok()).and_then(|json| parse(&json)) else {
        return;
    };
    if let Err(e) = try_restore(window, saved) {
        eprintln!("cannot restore the window placement: {e}");
    }
}

fn try_restore(window: &Window, (left, top, right, bottom, maximized): Saved) -> Result<()> {
    // Windows brings it back on screen if its monitor is gone.
    let placement = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        showCmd: SW_HIDE.0 as u32,
        rcNormalPosition: RECT { left, top, right, bottom },
        ..Default::default()
    };
    let hwnd = window.hwnd()?;
    // Twice: moving to a monitor with another scale resizes the window, the second call sets the saved size.
    for _ in 0..2 {
        unsafe { SetWindowPlacement(hwnd, &placement)? };
    }
    if maximized {
        // Applied when the window is shown.
        window.maximize()?;
    }
    Ok(())
}

fn parse(json: &[u8]) -> Option<Saved> {
    let saved: Saved = serde_json::from_slice(json).ok()?;
    (saved.0 < saved.2 && saved.1 < saved.3).then_some(saved)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn damaged_placement_is_ignored() {
        let saved = (-1200, 40, -100, 900, true);
        assert_eq!(parse(&serde_json::to_vec(&saved).unwrap()), Some(saved));
        assert_eq!(parse(b"[0,0,0,0,false]"), None);
        assert_eq!(parse(b"[10,10,"), None);
        assert_eq!(parse(b""), None);
    }
}
