# Fero Stickies (Rust)

A lightweight, offline-first, cross-platform Sticky Notes desktop app rebuilt in **Rust + egui** (`eframe`) while preserving the UI/UX design, features, and SQLite database schema of the original Flutter version.

## Why Rust + egui?
- **Low RAM (single-process, deferred viewports)**: Runs in **one** OS process sharing a single OpenGL context, font atlas, and SQLite connection (~94 MB total with 4 windows open, vs. ~694 MB in multi-process OpenGL mode on hybrid-GPU Windows laptops).
- **Cross-platform (Windows, macOS, Linux)**: Uses `eframe`/`egui` (`x11` + `wayland`), bundled `rusqlite`, `rfd`, `directories`, `image`, and `dark-light`, with automatic platform font and emoji detection (`Segoe UI` / `Segoe UI Emoji` on Windows, `Arial`/`Helvetica` / `Apple Color Emoji` on macOS, `DejaVu`/`Liberation`/`Noto Sans` / `NotoColorEmoji` on Linux).
- **100% Data Compatible**: Uses the exact same `fero_stickies.sqlite` schema (WAL mode, `notes` table, `idx_notes_updated_at`), Quill Delta JSON format, and `images/<note_id>/<uuid>.<ext>` relative paths.

## Build & Run
Install Rust from [rustup.rs](https://rustup.rs/), then run:

```powershell
cd fero_stickies_rust
cargo run --release
```

To run the compiled release binary directly afterwards:

```powershell
.\target\release\fero_stickies_rust.exe   # Windows
./target/release/fero_stickies_rust        # macOS / Linux
```

The release profile is tuned for a compact binary and low memory footprint (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`).

## Features
- **Main Notes List window (`340×620`, frameless draggable header)** with live case-insensitive search, empty states, and clean hide-on-close while floating notes remain open
- **Note preview cards** with folded bottom-right **dog-ear** indicator for open notes, formatted timestamps, and right-click context menu (`Open note` / `Delete note`)
- **Rounded floating sticky notes (`320×320`, min `220×180`)** with transparent `12px` rounded corners, edge/corner frameless resizing, and auto-hiding header & formatting toolbar when unfocused
- **Default sticky note palette**: `#FFF7D1` note body with `#FFF2AB` header and bottom formatting toolbar, plus 6 additional preset colors and a custom `#RRGGBB` color picker dialog
- **Always-on-top pin (`📌`)**, `+` new note (inherits parent color), and `...` overflow menu (`Notes list`, `Delete note`)
- **Rich text formatting**: Real system **Bold**, **Italic**, **Underline**, **Strikethrough**, and **Bullet lists** (`• `) with `Ctrl`/`Cmd` + `B` / `I` / `U` shortcuts
- **Plain paste**: Pasted multi-character text strips bold, italic, underline, and strikethrough while preserving list behavior
- **Local image import & inline display** stored under `<app_data>/images/<note_id>/<uuid>.<ext>`
- **400 ms debounced auto-save** + flush on blur/close; closing an empty note deletes it automatically
- **Light / Dark / Use system setting** color mode persisted to `settings.json`, with modal dialogs rendered above a dimmed background scrim
- **Embedded app icon**: `assets/logo.png` is compiled directly into the binary and applied across all windows on Windows, macOS, and Linux

## Project Layout
```text
fero_stickies_rust/
├── assets/
│   └── logo.png           # Embedded window / taskbar / dock icon
├── src/
│   ├── main.rs            # Entry point and embedded icon loader
│   ├── app_state.rs       # SharedState, deferred viewports, auto-save
│   ├── constants.rs       # Dimensions, presets, default #FFF7D1 yellow
│   ├── theme.rs           # Light/Dark/System themes, HSL NotePalette, system fonts
│   ├── data/              # SQLite WAL DB, repository, Delta JSON, media, settings
│   └── ui/                # List window, note cards, floating notes, toolbar, dialogs, icons
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## GitHub Notes
Commit `src/`, `assets/`, `Cargo.toml`, `Cargo.lock`, `README.md`, and a `.gitignore` ignoring `/target`. Do not commit `target/` or any local database/settings files.
