# Fero Stickies 📌

A lightweight, offline-first sticky notes application built with **PySide6 (Qt for Python)**. Features rich text editing, images, multiple color themes, and system tray integration.

## ✨ Features

- **Floating Sticky Notes** — Frameless, draggable windows that stay on top
- **Rich Text Editing** — Bold, italic, underline, strikethrough, bullet lists
- **Image Support** — Drag & drop or insert images (stored locally)
- **7 Preset Colors** + Custom Hex Colors
- **Always-on-Top** — Pin notes above other windows
- **Search** — Instant filtering across all notes
- **Light / Dark / System Theme** — Automatic or manual
- **System Tray** — Hide to tray, quick access
- **Auto-Save** — Debounced saving while typing
- **Keyboard Shortcuts** — Full keyboard navigation
- **SQLite + WAL** — Reliable local storage, concurrent access safe

## 🚀 Quick Start

### Prerequisites
- Python 3.9+
- pip

### Installation

```bash
# Clone or download this folder
cd fero_stickies_python

# Create virtual environment (recommended)
python -m venv venv
# Windows:
venv\Scripts\activate
# macOS/Linux:
source venv/bin/activate

# Install dependencies
pip install -r requirements.txt

# Run
python fero_stickies.py
```

### Build Executable (Optional)

```bash
pip install pyinstaller
pyinstaller --noconsole --onefile --name "Fero Stickies" fero_stickies.py
# Output: dist/Fero Stickies.exe
```

## ⌨️ Keyboard Shortcuts

### Main Window (Notes List)
| Shortcut | Action |
|----------|--------|
| `Ctrl+N` | New note |
| `Ctrl+F` | Focus search |
| `Escape` | Hide to tray |

### Sticky Note Window
| Shortcut | Action |
|----------|--------|
| `Escape` | Close note |
| `Ctrl+N` | New note (cascaded) |
| `Ctrl+Shift+P` | Toggle pin (always on top) |
| `Ctrl+Shift+L` | Open notes list |
| `Ctrl+Shift+D` | Delete note |

### Editor (inside sticky note)
| Shortcut | Action |
|----------|--------|
| `Ctrl+B` | Bold |
| `Ctrl+I` | Italic |
| `Ctrl+U` | Underline |
| `Ctrl+Shift+S` | Strikethrough |
| `Ctrl+Shift+L` | Toggle bullet list |
| `Ctrl+Z` / `Ctrl+Y` | Undo / Redo |

## 📁 Data Storage

All data is stored in your platform's app data directory:

| Platform | Location |
|----------|----------|
| Windows | `%APPDATA%\FeroStickies\` |
| macOS | `~/Library/Application Support/FeroStickies/` |
| Linux | `~/.local/share/FeroStickies/` |

Files:
- `fero_stickies.sqlite` — Notes database (WAL mode)
- `fero_stickies.sqlite-wal` / `-shm` — WAL temp files
- `images/<note_id>/` — Imported images per note

## 🎨 Customization

### Themes
The app supports three theme modes:
- **Light** — Clean white background
- **Dark** — Dark gray background (`#1E1E1E`)
- **System** — Follows OS setting (default)

Change via **Settings** (gear icon in main window).

### Note Colors
7 preset colors matching Microsoft Sticky Notes:
- `#FFF7B1` Yellow (default)
- `#CFF5C7` Green
- `#FFCFE3` Pink
- `#E1CFFF` Purple
- `#C4EAFF` Blue
- `#E6E6E6` Light Gray
- `#5C5C5C` Charcoal

Plus custom hex colors via the color picker.

## 🏗️ Architecture

Single-file application (`fero_stickies.py`) containing:

```
├── Database Layer          # SQLite with WAL mode
├── Repository/Media        # CRUD + image management
├── Settings Service        # Theme persistence (QSettings)
├── RichTextEdit            # QTextEdit with formatting shortcuts
├── FormatToolbar           # Bottom formatting bar
├── DraggableTitleBar       # Frameless window dragging + pin/settings/close
├── NoteCard                # Preview card in list
├── ColorPickerDialog       # Preset swatches + custom hex
├── SettingsDialog          # Theme selector
├── StickyNoteWindow        # Floating note window
└── NotesListWindow         # Main window + system tray
```

## 🔧 Development

### Project Structure
```
fero_stickies_python/
├── fero_stickies.py    # Main application (single file)
├── requirements.txt    # PySide6 dependency
└── README.md           # This file
```

### Key Design Decisions
- **Single file** — Easy distribution, no packaging complexity
- **HTML storage** — Native QTextEdit format, no Delta JSON parsing
- **WAL mode** — Safe concurrent reads/writes across windows
- **Frameless windows** — Custom title bars with native drag
- **System tray** — Background operation, quick access

## 🙏 Acknowledgments

- Built with [PySide6](https://wiki.qt.io/Qt_for_Python) (Qt for Python)
- Inspired by Microsoft Sticky Notes & the original Flutter version
- Icons from Qt's standard icon set

## 🌐 Author & Links

- **Website:** [ferodeveloper.com](https://ferodeveloper.com)
- **GitHub:** [Fero-Developer](https://github.com/Fero-Developer/)
- **Instagram:** [@ferodeveloper](https://www.instagram.com/ferodeveloper)
- **LinkedIn:** [fero-developer](https://www.linkedin.com/in/fero-developer)

## 📄 License

**GNU General Public License v3.0 (GPL-3.0)**

This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

See [LICENSE](../LICENSE) for full terms.

---

**Enjoy your sticky notes!** 📌
