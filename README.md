# RustyWapp

WhatsApp Web in its own Windows 10/11 window (Tauri 2 + WebView2). Unofficial, not affiliated with WhatsApp.

- Native Windows notifications; clicking one opens the conversation.
- Closing the window keeps the app in the system tray.
- Tray menu: start with Windows, open minimized (in the tray), quit.
- Links open in the default browser.
- Each download asks where to save the file; a notification then opens its folder.
- The window size and position are remembered.

## Build

Needs Rust and `cargo install tauri-cli --version "^2"`.

```
cargo tauri dev     # run (the "start with Windows" option is disabled in debug builds)
cargo tauri build   # exe and NSIS installer in src-tauri/target/release
```

Tests: `cargo test` in `src-tauri`.
