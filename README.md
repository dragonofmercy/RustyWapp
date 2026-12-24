<p align="center">
  <img src="src-tauri/icons/128x128.png" alt="RustyWapp" width="96" height="96">
</p>

<h1 align="center">RustyWapp</h1>

<p align="center">WhatsApp Web in its own lightweight window for Windows 10 and 11.</p>

<p align="center">
  <a href="https://github.com/dragonofmercy/RustyWapp/releases/latest"><img src="https://img.shields.io/github/v/release/dragonofmercy/RustyWapp?color=2563eb&label=version" alt="Version"></a>
  <a href="https://github.com/dragonofmercy/RustyWapp/releases"><img src="https://img.shields.io/github/downloads/dragonofmercy/RustyWapp/total?color=f59e0b&label=downloads" alt="Downloads"></a>
  <a href="https://www.microsoft.com/windows"><img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D7" alt="Windows 10 and 11, x64"></a>
  <a href="https://tauri.app/"><img src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-16a34a" alt="License: MIT"></a>
  <a href="https://github.com/dragonofmercy/RustyWapp/stargazers"><img src="https://img.shields.io/github/stars/dragonofmercy/RustyWapp?style=flat&color=eab308" alt="Stars"></a>
  <a href="https://ko-fi.com/dragonofmercy"><img src="https://img.shields.io/badge/Donate-Ko--fi-ff5e5b?logo=kofi&logoColor=white" alt="Donate on Ko-fi"></a>
</p>

RustyWapp opens [WhatsApp Web](https://web.whatsapp.com/) outside your browser and stays in the notification area, so messages keep coming in after you close the window.

RustyWapp is an unofficial app. It is not affiliated with, endorsed by or supported by WhatsApp or Meta.

## Features

- **Windows notifications** - new messages show as native notifications. Click one to open its conversation. The settings can limit them to one per conversation every 5 to 60 minutes.
- **Tray icon** - closing the window keeps RustyWapp running, with less memory, unless you turn off **Minimize to tray** in the settings. Left-click the icon to open it, right-click for the menu.
- **Start with Windows** (optional) - RustyWapp starts when you log on.
- **Open minimized** (optional) - RustyWapp starts in the tray, without showing its window.
- **Downloads** - choose where to save each file.
- **Reload button** - reload WhatsApp Web from the title bar when the page gets stuck.
- **Light or dark** - follows Windows until you switch the theme from the title bar or the settings.
- **Zoom** - make WhatsApp bigger or smaller, from 75% to 200%, in the settings.
- **English and French** - follows the language of Windows, or choose it in the settings.
- **Links** - links to other sites open in your default browser.
- **Updates** - when a new version is out, an arrow shows in the title bar: click it to download and install the update. Nothing is installed without your click. You can also use **Check for updates** in the tray menu.
- **Window placement** - the window reopens with the size and position you left it.

## Usage

1. Start RustyWapp and scan the QR code with WhatsApp on your phone (**Linked devices**).
2. Open the settings from the title bar to choose the language, the theme, the zoom, the notifications and the startup options. **Start with Windows** and **Open minimized** are also in the tray menu.
3. Close the window when you are done: RustyWapp keeps running in the tray. Use **Quit** in the tray menu to exit it.

## Where things are stored

- WhatsApp Web session and cache: `%LOCALAPPDATA%\com.rustywapp.app\`
- Settings and window position: `%APPDATA%\com.rustywapp.app\`

RustyWapp has no server and collects nothing: the window talks directly to WhatsApp Web, and updates are looked up on GitHub.

## Requirements

- Windows 10 or 11
- Microsoft Edge WebView2 Runtime (already included in Windows 11 and up-to-date Windows 10)

## Building from source

Requires [Rust](https://rustup.rs), [Node.js](https://nodejs.org) and the Tauri CLI (`cargo install tauri-cli --version "^2" --locked`).

```
npm ci
cargo tauri build --no-sign
```

The NSIS installer is written to `src-tauri\target\release\bundle\nsis\`. The `--no-sign` option skips signing the update files, which needs the maintainer's private key.

For development: `cargo tauri dev`. The "start with Windows" option is disabled there, so that it never registers the debug build. Run the tests with `cargo test` in `src-tauri`, after an `npm run build`, and check the pages with `npm run check`.

## AI disclaimer

This application is developed with the help of [Claude Code](https://claude.com/claude-code),
an AI coding assistant. I decide what gets built and review the changes, and every
feature is tested by hand by me before it is released.

## Support

If this project helps to increase your productivity, you can give me a cup of coffee :)

<a href="https://ko-fi.com/dragonofmercy"><img src="https://cdn.ko-fi.com/cdn/kofi2.png?v=3" alt="Donate" width="160"></a>

## License

MIT
