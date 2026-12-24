# Changelog

All notable changes to RustyWapp are listed here. The format follows [Keep a Changelog](https://keepachangelog.com) and versions follow [Semantic Versioning](https://semver.org).

## [1.0.0] - 2026-12-24

- New title bar with buttons to reload WhatsApp Web and to switch between the light and dark themes
- New updates show as an arrow in the title bar: one click downloads and installs them
- Settings window, with the theme, the startup options and an About page
- In English and in French: follows Windows, or choose the language in the settings
- Option to zoom WhatsApp, from 75% to 200%
- Option to limit notifications: after one, the next ones from the same conversation are muted for 5 to 60 minutes
- Option to quit RustyWapp when its window is closed, instead of keeping it in the tray
- The window opens at 1600x900 the first time, and is at least 1000x700 (less on a smaller screen)
- Uses about half the RAM while its window is closed in the tray
- Fixed: links that replaced WhatsApp in the window now open in the default browser
- Fixed: the check for updates is tried again when the network is not ready at startup
- Fixed: old notifications that did nothing when clicked are removed at startup and on reload
- Fixed: the window could reopen maximized when it was not

## [0.1.0] - 2026-12-24

- First release: WhatsApp Web in its own window, with native notifications and a tray icon
- Start with Windows and open minimized
- Choose where to save each download
- Signed updates, offered in an overlay above the clock
