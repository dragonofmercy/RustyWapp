//! Shows the page's web notifications as Windows toasts and reports clicks back to the page, which opens the conversation.

use crate::tray;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use tauri::{AppHandle, Manager, WebviewWindow};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{NotificationCloseRequestedEventHandler, NotificationReceivedEventHandler, SetPermissionStateCompletedHandler, take_pwstr};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{ToastDismissalReason, ToastNotification, ToastNotificationManager, ToastNotifier};
use windows::core::{BOOL, HSTRING, Interface, PWSTR, Result, w};

struct Shown {
    web: ICoreWebView2Notification,
    web_tag: String,
    toast: ToastNotification,
    notifier: ToastNotifier,
}

thread_local! {
    // Main thread only: WebView2 objects must not leave it. Holding the toast also keeps its Activated event alive.
    static SHOWN: RefCell<HashMap<u32, Shown>> = RefCell::default();
    static NEXT_ID: Cell<u32> = const { Cell::new(0) };
}

pub fn attach(window: &WebviewWindow) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let app = window.app_handle().clone();
    register_aumid(&app)?;
    window.with_webview(move |webview| {
        if let Err(e) = unsafe { listen(app, &webview.controller()) } {
            eprintln!("cannot listen to web notifications: {e}");
        }
    })?;
    Ok(())
}

/// Windows drops toasts from an unknown app id: declares ours, with its name and icon.
fn register_aumid(app: &AppHandle) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let dir = app.path().app_config_dir()?;
    std::fs::create_dir_all(&dir)?;
    let icon = dir.join("icon.png");
    std::fs::write(&icon, include_bytes!("../icons/128x128.png"))?;
    let key = windows_registry::CURRENT_USER.create(format!(r"Software\Classes\AppUserModelId\{}", app.config().identifier))?;
    key.set_string("DisplayName", "RustyWapp")?;
    key.set_string("IconUri", icon.to_string_lossy())?;
    Ok(())
}

unsafe fn listen(app: AppHandle, controller: &ICoreWebView2Controller) -> Result<()> {
    unsafe {
        let core = controller.CoreWebView2()?;
        // Granted up front: no permission prompt.
        let granted = SetPermissionStateCompletedHandler::create(Box::new(|result| result));
        core.cast::<ICoreWebView2_13>()?
            .Profile()?
            .cast::<ICoreWebView2Profile4>()?
            .SetPermissionState(COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, w!("https://web.whatsapp.com"), COREWEBVIEW2_PERMISSION_STATE_ALLOW, &granted)?;
        let received = NotificationReceivedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                // On failure the event stays unhandled and WebView2 shows the notification itself.
                match show(&app, args.Notification()?) {
                    Ok(()) => args.SetHandled(true)?,
                    Err(e) => eprintln!("cannot show toast: {e}"),
                }
            }
            Ok(())
        }));
        core.cast::<ICoreWebView2_24>()?.add_NotificationReceived(&received, &mut 0)
    }
}

unsafe fn show(app: &AppHandle, web: ICoreWebView2Notification) -> Result<()> {
    let (mut title, mut body, mut tag, mut silent) = (PWSTR::null(), PWSTR::null(), PWSTR::null(), BOOL::default());
    unsafe {
        web.Title(&mut title)?;
        web.Body(&mut body)?;
        web.Tag(&mut tag)?;
        web.IsSilent(&mut silent)?;
    }
    let web_tag = take_pwstr(tag);
    let id = NEXT_ID.replace(NEXT_ID.get().wrapping_add(1));

    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(toast_xml(&take_pwstr(title), &take_pwstr(body), silent.as_bool())))?;
    let toast = ToastNotification::CreateToastNotification(&doc)?;
    // Toast events come on another thread.
    let handle = app.clone();
    toast.Activated(&TypedEventHandler::new(move |_, _| {
        let app = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            tray::show_window(&app);
            if let Some(shown) = take(id) {
                let _ = unsafe { shown.web.ReportClicked() };
            }
        });
        Ok(())
    }))?;
    let handle = app.clone();
    toast.Dismissed(&TypedEventHandler::new(move |_, args: windows::core::Ref<windows::UI::Notifications::ToastDismissedEventArgs>| {
        // A timed out toast moves to the notification center, where it can still be clicked.
        if args.ok()?.Reason()? == ToastDismissalReason::UserCanceled {
            let _ = handle.run_on_main_thread(move || close(id));
        }
        Ok(())
    }))?;
    // The page closes its notification, e.g. once the message is read on the phone.
    let closed = NotificationCloseRequestedEventHandler::create(Box::new(move |_, _| {
        close(id);
        Ok(())
    }));
    unsafe { web.add_CloseRequested(&closed, &mut 0)? };

    // Same web tag: the new notification replaces the old one.
    let replaced = SHOWN.with_borrow(|s| s.iter().find(|(_, old)| !web_tag.is_empty() && old.web_tag == web_tag).map(|(id, _)| *id));
    if let Some(old) = replaced {
        close(old);
    }
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(&app.config().identifier))?;
    notifier.Show(&toast)?;
    let _ = unsafe { web.ReportShown() };
    SHOWN.with_borrow_mut(|s| s.insert(id, Shown { web, web_tag, toast, notifier }));
    Ok(())
}

fn take(id: u32) -> Option<Shown> {
    SHOWN.with_borrow_mut(|s| s.remove(&id))
}

fn close(id: u32) {
    if let Some(shown) = take(id) {
        let _ = shown.notifier.Hide(&shown.toast);
        let _ = unsafe { shown.web.ReportClosed() };
    }
}

/// On exit: a toast left in the notification center could no longer open its conversation.
pub fn clear(aumid: &str) {
    if let Err(e) = ToastNotificationManager::History().and_then(|h| h.ClearWithId(&HSTRING::from(aumid))) {
        eprintln!("cannot clear toasts: {e}");
    }
}

/// Message text comes from other people: escaped, and stripped of the control characters XML forbids.
fn escape(text: &str) -> String {
    let text: String = text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect();
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn toast_xml(title: &str, body: &str, silent: bool) -> String {
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual><audio silent=\"{silent}\"/></toast>",
        escape(title),
        escape(body)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostile_message_text_stays_text() {
        let doc = XmlDocument::new().unwrap();
        doc.LoadXml(&HSTRING::from(toast_xml("Alice & <Bob>", "</text><actions/>\u{1} \"ok\" 👍\nline 2", true))).unwrap();
        let texts = doc.GetElementsByTagName(&HSTRING::from("text")).unwrap();
        assert_eq!(texts.Length().unwrap(), 2);
        assert_eq!(texts.Item(0).unwrap().InnerText().unwrap(), "Alice & <Bob>");
        assert_eq!(texts.Item(1).unwrap().InnerText().unwrap(), "</text><actions/> \"ok\" 👍\nline 2");
        assert_eq!(doc.GetElementsByTagName(&HSTRING::from("actions")).unwrap().Length().unwrap(), 0);
    }
}
