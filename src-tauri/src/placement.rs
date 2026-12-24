//! Remembers where the main window was. tauri-plugin-window-state only follows windows with a single webview.

use crate::settings::{self, Result};
use tauri::{LogicalSize, Manager, Window};
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowPlacement, SW_HIDE, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED, SetWindowPlacement, WINDOWPLACEMENT, WPF_RESTORETOMAXIMIZED};

/// Left, top, right and bottom when not maximized, then whether it is maximized.
type Saved = (i32, i32, i32, i32, bool);

/// Logical pixels.
const MIN_SIZE: (f64, f64) = (1000.0, 700.0);
const FILE: &str = "window-placement.json";

/// At most the smallest screen: the window must fit in all of them, e.g. a 1366x768 laptop at 125% is only 614 high.
/// To call before `restore`: it would undo the maximized state.
pub fn set_min_size(window: &Window) -> tauri::Result<()> {
    let screens = window.available_monitors()?.into_iter().map(|monitor| monitor.work_area().size.to_logical(monitor.scale_factor()));
    window.set_min_size(Some(min_size(screens)))
}

fn min_size(screens: impl Iterator<Item = LogicalSize<f64>>) -> LogicalSize<f64> {
    screens.fold(MIN_SIZE.into(), |min: LogicalSize<f64>, screen| LogicalSize::new(min.width.min(screen.width), min.height.min(screen.height)))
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
    // The flag only means something when minimized.
    let minimized_from_maximized = placement.showCmd == SW_SHOWMINIMIZED.0 as u32 && placement.flags.contains(WPF_RESTORETOMAXIMIZED);
    // is_maximized: restored as maximized but not shown yet, Windows does not know.
    let maximized = placement.showCmd == SW_SHOWMAXIMIZED.0 as u32 || minimized_from_maximized || window.is_maximized()?;
    let RECT { left, top, right, bottom } = placement.rcNormalPosition;
    settings::write(window.app_handle(), FILE, Some(&serde_json::to_string(&(left, top, right, bottom, maximized))?))
}

/// To call while the window is still hidden. Without a saved placement, the window keeps its default one.
pub fn restore(window: &Window) {
    let Some(saved) = settings::read(window.app_handle(), FILE).and_then(|json| parse(&json)) else {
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

fn parse(json: &str) -> Option<Saved> {
    let saved: Saved = serde_json::from_str(json).ok()?;
    (saved.0 < saved.2 && saved.1 < saved.3).then_some(saved)
}

#[cfg(test)]
mod tests {
    use super::{min_size, parse};
    use tauri::LogicalSize;

    #[test]
    fn min_size_fits_every_screen() {
        let size = |screens: &[(f64, f64)]| min_size(screens.iter().map(|&screen| screen.into()));
        assert_eq!(size(&[(3840.0, 1552.0), (1920.0, 1152.0)]), LogicalSize::new(1000.0, 700.0));
        assert_eq!(size(&[(3840.0, 1552.0), (1280.0, 680.0)]), LogicalSize::new(1000.0, 680.0));
    }

    #[test]
    fn damaged_placement_is_ignored() {
        let saved = (-1200, 40, -100, 900, true);
        assert_eq!(parse(&serde_json::to_string(&saved).unwrap()), Some(saved));
        assert_eq!(parse("[0,0,0,0,false]"), None);
        assert_eq!(parse("[10,10,"), None);
        assert_eq!(parse(""), None);
    }
}
