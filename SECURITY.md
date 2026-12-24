# Security policy

## Supported versions

Only the [latest release](https://github.com/dragonofmercy/RustyWapp/releases/latest) receives security fixes. RustyWapp offers the update when it starts, then once a day.

## Reporting a vulnerability

Please do not open a public issue for a security problem. Use the [private report form](https://github.com/dragonofmercy/RustyWapp/security/advisories/new) instead (a GitHub account is required). Only the maintainer can read the report until it is published.

Include the RustyWapp version, your Windows version, the steps to reproduce the problem and what an attacker could do with it. Remove anything personal first, such as messages, contacts, phone numbers or folder paths, and never attach the `%LOCALAPPDATA%\com.rustywapp.app` folder: it holds your WhatsApp session.

RustyWapp is maintained by one person in their spare time, so there is no guaranteed response time. Once a fix is released, the report is published as a security advisory, with credit to you if you want it.

## Scope

Reports about RustyWapp itself, its installer and its automatic updates belong here. If the problem comes from WhatsApp Web, or from a dependency such as Tauri or WebView2, report it to that project, unless the way RustyWapp uses it is the cause.
