<p align="center">
  <img src="logo.png" alt="Fero Stickies logo" width="96" />
</p>

# Fero Stickies

A lightweight, open-source, **offline-first** desktop Sticky Notes app inspired by Microsoft Sticky Notes — **no sign-in, no cloud account, and no tracking**.

Available in three desktop implementations sharing the same local SQLite schema and image layout: **Flutter**, **Rust (`eframe`/`egui`)**, and **Python (PySide6)**.

## Features
- **Floating sticky notes** with rounded corners, frameless drag headers, and edge/corner resizing
- **Auto-hiding UI:** the top header and bottom formatting toolbar hide automatically when a note loses focus
- **Always-on-top pin toggle (`📌`)** placed right in the note header (before `+`)
- **Rich text formatting:** Bold, Italic, Underline, Strikethrough, and Bullet Lists (`Ctrl`/`Cmd` + `B` / `I` / `U`)
- **Plain paste:** pasted text strips inline formatting while keeping bullet list behavior *(Rust)*
- **Image import** stored locally inside the app's data folder (relative paths in Delta JSON)
- **7 preset note colors + custom hex color picker** from the `...` menu (`#FFF7D1` default yellow with `#FFF2AB` header/toolbar in Rust)
- **Notes List window** with live search, timestamps, and a folded bottom-right corner indicator on open notes
- **Theme modes:** Light, Dark, and Use system setting
- **Smart close/delete:** Closing (`×`) hides non-empty notes without deleting them; closing an **empty** note deletes it automatically; deleting a note asks for confirmation and closes its window if open
- **100% local storage:** SQLite (WAL mode) + Quill Delta JSON + managed local `images/` folder

## Repository Structure
- **Flutter Desktop App** ([`fero_stickies_flutter/`](fero_stickies_flutter/README.md)) — Cross-platform desktop app (Windows, Linux, macOS) built with Flutter, Riverpod, SQLite (FFI), and `flutter_quill`.
- **Rust Desktop App** ([`fero_stickies_rust/`](fero_stickies_rust/README.md)) — Lightweight, low-RAM cross-platform app (Windows, macOS, Linux) built with `eframe`/`egui` and bundled `rusqlite` (~94 MB total in single-process deferred-viewport mode).
- **Python Desktop App** ([`fero_stickies_python/`](fero_stickies_python/README.md)) — Lightweight single-file alternative built with PySide6 (Qt for Python).

> Note: This project targets desktop platforms only (`android/` and `ios/` are excluded from version control).

## Getting Started

### Flutter
**Prerequisites**
- Flutter SDK (desktop support enabled for Windows, Linux, or macOS)
- On Linux: `libsqlite3-dev`

```bash
flutter pub get
flutter run -d windows
```

For better performance and lower RAM usage when testing multiple open notes:
```bash
flutter run -d windows --release
```

### Rust
**Prerequisites**
- Rust toolchain (install via `rustup`)

```bash
cd fero_stickies_rust
cargo run --release
```

The standalone release binary is written to `fero_stickies_rust/target/release/fero_stickies_rust` (`.exe` on Windows).

### Data Storage
All notes and imported images are stored locally on your machine:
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

