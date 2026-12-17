# Fero Stickies

A lightweight, open-source, **offline-first** desktop Sticky Notes app inspired by Microsoft Sticky Notes — built with Flutter, **no sign-in, no cloud account, and no tracking**.

## Features
- **Floating sticky note windows** with rounded corners and frameless drag headers
- **Auto-hiding UI:** the top header and bottom formatting toolbar hide automatically when a note loses focus
- **Always-on-top pin toggle** placed right in the note header (before `+`)
- **Rich text formatting:** Bold, Italic, Underline, Strikethrough, and Bullet Lists
- **Image import** stored locally inside the app's data folder (relative paths in Delta JSON)
- **7 preset note colors + custom hex color picker** from the `...` menu
- **Notes List window** with live search, timestamps, and a folded bottom-right corner indicator on open notes
- **Theme modes:** Light, Dark, and Use system setting
- **Smart close/delete:** Closing (`×`) hides non-empty notes without deleting them; closing an **empty** note deletes it automatically; deleting a note asks for confirmation and closes its window if open
- **100% local storage:** SQLite (WAL mode) + Quill Delta JSON + managed local `images/` folder

## Repository Structure
- **Flutter Desktop App** (root directory) — Cross-platform desktop app (Windows, Linux, macOS) built with Flutter, Riverpod, SQLite (FFI), and `flutter_quill`.
- **Python Desktop App** ([`fero_stickies_python/`](fero_stickies_python/README.md)) — Lightweight single-file alternative built with PySide6 (Qt for Python).

> Note: This project targets desktop platforms only (`android/` and `ios/` are excluded from version control).

## Getting Started (Flutter)

### Prerequisites
- Flutter SDK (desktop support enabled for Windows, Linux, or macOS)
- On Linux: `libsqlite3-dev`

### Run locally
```bash
flutter pub get
flutter run -d windows
```

For better performance and lower RAM usage when testing multiple open notes:
```bash
flutter run -d windows --release
```

### Data Storage
All notes and imported images are stored locally on your machine using `path_provider`:
- **Database:** `fero_stickies.sqlite` (SQLite with WAL mode)
- **Images:** `images/<note_id>/<uuid>.<ext>`

## Contributing
Contributions, bug reports, and pull requests are welcome. If you modify and redistribute this project, please keep your changes open-source under **GPL-3.0** and clearly state what you changed.

## Author & Links
- **Website:** [ferodeveloper.com](https://ferodeveloper.com)
- **GitHub:** [Fero-Developer](https://github.com/Fero-Developer/)
- **Instagram:** [@ferodeveloper](https://www.instagram.com/ferodeveloper)
- **LinkedIn:** [fero-developer](https://www.linkedin.com/in/fero-developer)

## License & Name Notice
Copyright © 2026 **ferodeveloper**.

This project is licensed under the **GNU General Public License v3.0 (GPL-3.0)** — see the [LICENSE](LICENSE) file for details.

> The names **Fero Stickies** and **ferodeveloper** are reserved for the official project and author. Unofficial forks or modified versions must clearly state their modifications and must not use these names to imply endorsement.
