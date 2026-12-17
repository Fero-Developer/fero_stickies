#!/usr/bin/env python3
"""
Fero Stickies - Single-file Python Sticky Notes App
====================================================
A lightweight, offline-first sticky notes clone built with PySide6 (Qt for Python).
Features:
- Main notes list window with search
- Floating sticky note windows (rich text + images)
- SQLite database with WAL mode
- Frameless draggable windows, always-on-top
- Color themes (7 presets + custom)
- Auto-save with debounce
- System tray integration
- Light/Dark/System theme support

Run: python fero_stickies.py
Requirements: pip install PySide6

Copyright (C) 2026  Fares

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program.  If not, see <https://www.gnu.org/licenses/>.
"""

import sys
import os
import json
import sqlite3
import uuid
import shutil
import subprocess
import threading
import time
from datetime import datetime
from pathlib import Path
from typing import Optional, List, Dict, Any, Callable
from dataclasses import dataclass, field
from enum import Enum

from PySide6.QtCore import (
    Qt, QTimer, QSettings, QPoint, QSize, QRect, QUrl, QEvent,
    Signal, QObject, QThread, QMutex, QWaitCondition, QRegularExpression
)
from PySide6.QtGui import (
    QAction, QIcon, QPixmap, QColor, QFont, QTextCharFormat, QTextCursor,
    QTextDocument, QTextImageFormat, QDesktopServices, QClipboard,
    QKeySequence, QShortcut, QCloseEvent, QShowEvent, QHideEvent,
    QPainter, QPen, QBrush, QLinearGradient, QPalette, QMouseEvent,
    QContextMenuEvent, QTextListFormat, QWheelEvent, QFontDatabase, QPolygon
)
from PySide6.QtWidgets import (
    QApplication, QListView, QMainWindow, QWidget, QVBoxLayout, QHBoxLayout, QLabel,
    QPushButton, QLineEdit, QTextEdit, QListWidget, QListWidgetItem,
    QMenu, QSystemTrayIcon, QDialog, QDialogButtonBox, QColorDialog,
    QMessageBox, QInputDialog, QFileDialog, QScrollArea, QFrame,
    QSizePolicy, QStyle, QStyleOption, QGraphicsDropShadowEffect,
    QRadioButton, QButtonGroup, QToolButton, QMenuBar, QStatusBar
)
from PySide6.QtWebEngineWidgets import QWebEngineView
from PySide6.QtWebChannel import QWebChannel

# ──────────────────────────────────────────────────────────────────────────────
# CONSTANTS & CONFIGURATION
# ──────────────────────────────────────────────────────────────────────────────

APP_NAME = "Fero Stickies"
DB_FILE = "fero_stickies.sqlite"
IMAGES_FOLDER = "images"
NOTE_DEFAULT_WIDTH = 320
NOTE_DEFAULT_HEIGHT = 320
NOTE_MIN_WIDTH = 220
NOTE_MIN_HEIGHT = 180
LIST_WINDOW_WIDTH = 340
LIST_WINDOW_HEIGHT = 620
NEW_NOTE_OFFSET = 28
AUTO_SAVE_DEBOUNCE_MS = 400
EMPTY_HTML = ""

PRESET_COLORS = [
    "#FFF7B2",  # Yellow (default)
    "#CFF5C7",  # Green
    "#FFBBD8",  # Pink
    "#C39EFF",  # Purple
    "#62C8FF",  # Blue
    "#E6E6E6",  # Light Gray
    "#5C5C5C",  # Charcoal / Dark Gray
]
DEFAULT_COLOR = PRESET_COLORS[0]

ORG_NAME = "FeroStickies"
SETTINGS_THEME_KEY = "theme_mode"  # light, dark, system

# ──────────────────────────────────────────────────────────────────────────────
# UTILITY FUNCTIONS
# ──────────────────────────────────────────────────────────────────────────────

def get_app_data_dir() -> Path:
    """Get platform-appropriate app data directory."""
    if sys.platform == "win32":
        base = Path(os.environ.get("APPDATA", Path.home() / "AppData" / "Roaming"))
    elif sys.platform == "darwin":
        base = Path.home() / "Library" / "Application Support"
    else:
        base = Path(os.environ.get("XDG_DATA_HOME", Path.home() / ".local" / "share"))
    app_dir = base / APP_NAME
    app_dir.mkdir(parents=True, exist_ok=True)
    return app_dir

def color_from_hex(hex_str: str) -> QColor:
    """Parse #RRGGBB or #AARRGGBB hex string to QColor."""
    cleaned = hex_str.replace("#", "").strip()
    if len(cleaned) == 6:
        return QColor(int(cleaned, 16) | 0xFF000000)
    if len(cleaned) == 8:
        return QColor(int(cleaned, 16))
    return QColor(DEFAULT_COLOR)

def color_to_hex(color: QColor) -> str:
    """Convert QColor to uppercase #RRGGBB string."""
    return f"#{color.rgb() & 0x00FFFFFF:06X}"

def derive_palette(base_hex: str) -> Dict[str, QColor]:
    """Derive harmonious header, body, border, text colors from base hex."""
    base = color_from_hex(base_hex)
    hsl = base.toHsl()
    is_dark = base.lightness() < 128  # Qt lightness is 0-255

    if is_dark:
        header = QColor.fromHsl(hsl.hue(), hsl.saturation(), min(hsl.lightness() + 20, 255))
        border = QColor.fromHsl(hsl.hue(), hsl.saturation(), min(hsl.lightness() + 35, 255))
        text = QColor(0xF5F5F5)
        muted = QColor(0xBDBDBD)
    else:
        header = QColor.fromHsl(hsl.hue(), hsl.saturation(), max(hsl.lightness() - 18, 0))
        border = QColor.fromHsl(hsl.hue(), hsl.saturation(), max(hsl.lightness() - 35, 0))
        text = QColor(0x1F1F1F)
        muted = QColor(0x5F5F5F)

    return {"body": base, "header": header, "border": border, "text": text, "muted": muted}

def format_timestamp(epoch_ms: int) -> str:
    """Format timestamp as 'HH:MM AM/PM' today or 'MM/DD/YYYY' otherwise."""
    dt = datetime.fromtimestamp(epoch_ms / 1000)
    now = datetime.now()
    if dt.date() == now.date():
        hour12 = dt.hour % 12 or 12
        return f"{hour12}:{dt.minute:02d} {'PM' if dt.hour >= 12 else 'AM'}"
    return f"{dt.month}/{dt.day}/{dt.year}"

# ──────────────────────────────────────────────────────────────────────────────
# DATABASE LAYER
# ──────────────────────────────────────────────────────────────────────────────

class Database:
    """SQLite database with WAL mode for concurrent access."""
    _instance = None
    _lock = threading.Lock()

    def __new__(cls):
        with cls._lock:
            if cls._instance is None:
                cls._instance = super().__new__(cls)
                cls._instance._initialized = False
            return cls._instance

    def __init__(self):
        if self._initialized:
            return
        self._db_path = get_app_data_dir() / DB_FILE
        self._conn: Optional[sqlite3.Connection] = None
        self._init_db()
        self._initialized = True

    def _get_conn(self) -> sqlite3.Connection:
        if self._conn is None:
            self._conn = sqlite3.connect(str(self._db_path), check_same_thread=False)
            self._conn.execute("PRAGMA journal_mode = WAL;")
            self._conn.execute("PRAGMA busy_timeout = 5000;")
            self._conn.execute("PRAGMA foreign_keys = ON;")
            self._conn.row_factory = sqlite3.Row
        return self._conn

    def _init_db(self):
        conn = self._get_conn()
        conn.executescript("""
            CREATE TABLE IF NOT EXISTS notes (
                id TEXT PRIMARY KEY,
                content_json TEXT NOT NULL,
                plain_text TEXT NOT NULL,
                color_hex TEXT NOT NULL,
                is_always_on_top INTEGER NOT NULL DEFAULT 0,
                is_open INTEGER NOT NULL DEFAULT 1,
                pos_x REAL,
                pos_y REAL,
                width REAL NOT NULL,
                height REAL NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_notes_updated_at ON notes (updated_at DESC);
        """)
        conn.commit()

    def execute(self, query: str, params: tuple = ()) -> sqlite3.Cursor:
        return self._get_conn().execute(query, params)

    def fetchall(self, query: str, params: tuple = ()) -> List[sqlite3.Row]:
        return self._get_conn().execute(query, params).fetchall()

    def fetchone(self, query: str, params: tuple = ()) -> Optional[sqlite3.Row]:
        return self._get_conn().execute(query, params).fetchone()

    def commit(self):
        self._get_conn().commit()

    def close(self):
        if self._conn:
            self._conn.close()
            self._conn = None

# ──────────────────────────────────────────────────────────────────────────────
# DATA MODELS
# ──────────────────────────────────────────────────────────────────────────────

@dataclass
class NoteModel:
    id: str
    content_json: str
    plain_text: str
    color_hex: str
    is_always_on_top: bool = False
    is_open: bool = True
    pos_x: Optional[float] = None
    pos_y: Optional[float] = None
    width: float = NOTE_DEFAULT_WIDTH
    height: float = NOTE_DEFAULT_HEIGHT
    created_at: int = 0
    updated_at: int = 0

    @classmethod
    def from_row(cls, row: sqlite3.Row) -> "NoteModel":
        return cls(
            id=row["id"],
            content_json=row["content_json"],
            plain_text=row["plain_text"],
            color_hex=row["color_hex"],
            is_always_on_top=bool(row["is_always_on_top"]),
            is_open=bool(row["is_open"]),
            pos_x=row["pos_x"],
            pos_y=row["pos_y"],
            width=row["width"] or NOTE_DEFAULT_WIDTH,
            height=row["height"] or NOTE_DEFAULT_HEIGHT,
            created_at=row["created_at"],
            updated_at=row["updated_at"],
        )

    def to_dict(self) -> Dict[str, Any]:
        return {
            "id": self.id,
            "content_json": self.content_json,
            "plain_text": self.plain_text,
            "color_hex": self.color_hex,
            "is_always_on_top": 1 if self.is_always_on_top else 0,
            "is_open": 1 if self.is_open else 0,
            "pos_x": self.pos_x,
            "pos_y": self.pos_y,
            "width": self.width,
            "height": self.height,
            "created_at": self.created_at,
            "updated_at": self.updated_at,
        }

# ──────────────────────────────────────────────────────────────────────────────
# REPOSITORY & MEDIA SERVICE
# ──────────────────────────────────────────────────────────────────────────────

class MediaService:
    """Manages imported images on disk."""

    def __init__(self, db: Database):
        self._db = db
        self._images_root = get_app_data_dir() / IMAGES_FOLDER
        self._images_root.mkdir(parents=True, exist_ok=True)

    def import_image(self, note_id: str, source_path: str) -> str:
        """Copy image to note's folder, return relative path."""
        note_dir = self._images_root / note_id
        note_dir.mkdir(parents=True, exist_ok=True)

        ext = Path(source_path).suffix.lower() or ".png"
        filename = f"{uuid.uuid4().hex}{ext}"
        dest = note_dir / filename
        shutil.copy2(source_path, dest)

        return f"{IMAGES_FOLDER}/{note_id}/{filename}"

    def resolve_image(self, relative_path: str) -> Path:
        """Convert relative path to absolute file path."""
        return get_app_data_dir() / relative_path

    def delete_note_images(self, note_id: str):
        """Delete all images for a note."""
        note_dir = self._images_root / note_id
        if note_dir.exists():
            shutil.rmtree(note_dir)

class NoteRepository:
    """Handles all CRUD operations for notes."""

    def __init__(self, db: Database, media: MediaService):
        self._db = db
        self._media = media

    def create_note(self, color_hex: str = DEFAULT_COLOR, pos_x: float = None,
                    pos_y: float = None, is_open: bool = True) -> NoteModel:
        now = int(datetime.now().timestamp() * 1000)
        note = NoteModel(
            id=uuid.uuid4().hex,
            content_json=EMPTY_HTML,
            plain_text="",
            color_hex=color_hex,
            is_open=is_open,
            pos_x=pos_x,
            pos_y=pos_y,
            created_at=now,
            updated_at=now,
        )
        self._db.execute("""
            INSERT INTO notes (id, content_json, plain_text, color_hex, is_always_on_top,
                               is_open, pos_x, pos_y, width, height, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        """, (note.id, note.content_json, note.plain_text, note.color_hex,
              1 if note.is_always_on_top else 0, 1 if note.is_open else 0,
              note.pos_x, note.pos_y, note.width, note.height,
              note.created_at, note.updated_at))
        self._db.commit()
        return note

    def get_all_notes(self) -> List[NoteModel]:
        rows = self._db.fetchall("SELECT * FROM notes ORDER BY updated_at DESC")
        return [NoteModel.from_row(r) for r in rows]

    def get_open_notes(self) -> List[NoteModel]:
        rows = self._db.fetchall(
            "SELECT * FROM notes WHERE is_open = 1 ORDER BY updated_at DESC")
        return [NoteModel.from_row(r) for r in rows]

    def get_note(self, note_id: str) -> Optional[NoteModel]:
        row = self._db.fetchone("SELECT * FROM notes WHERE id = ?", (note_id,))
        return NoteModel.from_row(row) if row else None

    def search_notes(self, query: str) -> List[NoteModel]:
        trimmed = query.strip()
        if not trimmed:
            return self.get_all_notes()
        rows = self._db.fetchall(
            "SELECT * FROM notes WHERE plain_text LIKE ? COLLATE NOCASE ORDER BY updated_at DESC",
            (f"%{trimmed}%",))
        return [NoteModel.from_row(r) for r in rows]

    def update_content(self, note_id: str, content_json: str, plain_text: str):
        now = int(datetime.now().timestamp() * 1000)
        self._db.execute("""
            UPDATE notes SET content_json = ?, plain_text = ?, updated_at = ?
            WHERE id = ?
        """, (content_json, plain_text, now, note_id))
        self._db.commit()

    def update_color(self, note_id: str, color_hex: str):
        now = int(datetime.now().timestamp() * 1000)
        self._db.execute(
            "UPDATE notes SET color_hex = ?, updated_at = ? WHERE id = ?",
            (color_hex, now, note_id))
        self._db.commit()

    def update_always_on_top(self, note_id: str, is_always_on_top: bool):
        self._db.execute(
            "UPDATE notes SET is_always_on_top = ? WHERE id = ?",
            (1 if is_always_on_top else 0, note_id))
        self._db.commit()

    def update_open_state(self, note_id: str, is_open: bool):
        self._db.execute(
            "UPDATE notes SET is_open = ? WHERE id = ?",
            (1 if is_open else 0, note_id))
        self._db.commit()

    def update_window_bounds(self, note_id: str, pos_x: float, pos_y: float,
                             width: float, height: float):
        self._db.execute("""
            UPDATE notes SET pos_x = ?, pos_y = ?, width = ?, height = ?
            WHERE id = ?
        """, (pos_x, pos_y, width, height, note_id))
        self._db.commit()

    def delete_note(self, note_id: str):
        self._db.execute("DELETE FROM notes WHERE id = ?", (note_id,))
        self._db.commit()
        self._media.delete_note_images(note_id)

# ──────────────────────────────────────────────────────────────────────────────
# SETTINGS SERVICE
# ──────────────────────────────────────────────────────────────────────────────

class SettingsService:
    """Persists app settings (theme mode)."""

    def __init__(self):
        self._settings = QSettings(ORG_NAME, APP_NAME)

    def load_theme_mode(self) -> str:
        return self._settings.value(SETTINGS_THEME_KEY, "system")

    def save_theme_mode(self, mode: str):
        self._settings.setValue(SETTINGS_THEME_KEY, mode)

# ──────────────────────────────────────────────────────────────────────────────
# RICH TEXT EDITOR (HTML-based using QTextEdit)
# ──────────────────────────────────────────────────────────────────────────────

class RichTextEdit(QTextEdit):
    """Enhanced QTextEdit with formatting toolbar integration."""

    contentChanged = Signal()

    def __init__(self, palette: Dict[str, QColor], media_service: MediaService,
                 note_id: str, parent=None):
        super().__init__(parent)
        self._palette = palette
        self._media = media_service
        self._note_id = note_id
        self._setup_editor()

    def _setup_editor(self):
        self.setAcceptRichText(True)
        self.setPlaceholderText("Take a note...")
        self.setStyleSheet(f"""
            QTextEdit {{
                background-color: {self._palette['body'].name()};
                color: {self._palette['text'].name()};
                border: none;
                font-size: 15px;
                line-height: 1.4;
                padding: 8px;
            }}
            QTextEdit::viewport {{
                background-color: {self._palette['body'].name()};
                border: none;
            }}
        """)
        self.textChanged.connect(self._on_text_changed)
        self.setContextMenuPolicy(Qt.CustomContextMenu)
        self.customContextMenuRequested.connect(self._show_context_menu)

        # Enable image drop
        self.setAcceptDrops(True)

        # Keyboard shortcuts
        self._setup_shortcuts()

    def _setup_shortcuts(self):
        # Bold
        QShortcut(QKeySequence.StandardKey.Bold, self, self.toggle_bold)
        # Italic
        QShortcut(QKeySequence.StandardKey.Italic, self, self.toggle_italic)
        # Underline
        QShortcut(QKeySequence.StandardKey.Underline, self, self.toggle_underline)
        # Undo/Redo
        QShortcut(QKeySequence.StandardKey.Undo, self, self.undo)
        QShortcut(QKeySequence.StandardKey.Redo, self, self.redo)
        # Strikethrough (Ctrl+Shift+S)
        QShortcut(QKeySequence("Ctrl+Shift+S"), self, self.toggle_strikeout)
        # Bullet list (Ctrl+Shift+L)
        QShortcut(QKeySequence("Ctrl+Shift+L"), self, self.toggle_bullet_list)

    def _on_text_changed(self):
        self.contentChanged.emit()

    def _show_context_menu(self, pos):
        menu = self.createStandardContextMenu()
        menu.addSeparator()
        insert_img = menu.addAction("Insert Image...")
        insert_img.triggered.connect(self._insert_image)
        menu.exec(self.mapToGlobal(pos))

    def _insert_image(self):
        path, _ = QFileDialog.getOpenFileName(
            self, "Insert Image", "",
            "Images (*.png *.jpg *.jpeg *.gif *.bmp *.webp)")
        if path:
            relative = self._media.import_image(self._note_id, path)
            absolute = self._media.resolve_image(relative)
            self._insert_image_at_cursor(str(absolute))

    def _insert_image_at_cursor(self, image_path: str):
        cursor = self.textCursor()
        fmt = QTextImageFormat()
        fmt.setName(image_path)
        fmt.setWidth(400)  # Max width
        cursor.insertImage(fmt)

    def get_html(self) -> str:
        return self.toHtml()

    def get_plain_text(self) -> str:
        return self.toPlainText().strip()

    def set_html(self, html: str):
        self.setHtml(html)

    def apply_format(self, fmt: QTextCharFormat):
        cursor = self.textCursor()
        if cursor.hasSelection():
            cursor.mergeCharFormat(fmt)
        else:
            self.setCurrentCharFormat(fmt)

    def toggle_format(self, property_name: str, value: Any):
        cursor = self.textCursor()
        fmt = cursor.charFormat()
        current = fmt.property(property_name)
        if current == value:
            fmt.setProperty(property_name, None)  # Clear property
        else:
            fmt.setProperty(property_name, value)
        self.apply_format(fmt)

    def toggle_bold(self):
        cursor = self.textCursor()
        fmt = cursor.charFormat()
        weight = fmt.fontWeight()
        fmt.setFontWeight(QFont.Normal if weight == QFont.Bold else QFont.Bold)
        self.apply_format(fmt)

    def toggle_italic(self):
        cursor = self.textCursor()
        fmt = cursor.charFormat()
        fmt.setFontItalic(not fmt.fontItalic())
        self.apply_format(fmt)

    def toggle_underline(self):
        cursor = self.textCursor()
        fmt = cursor.charFormat()
        fmt.setFontUnderline(not fmt.fontUnderline())
        self.apply_format(fmt)

    def toggle_strikeout(self):
        cursor = self.textCursor()
        fmt = cursor.charFormat()
        fmt.setFontStrikeOut(not fmt.fontStrikeOut())
        self.apply_format(fmt)

    def toggle_bullet_list(self):
        cursor = self.textCursor()
        if cursor.currentList():
            # Remove list - set block format to normal
            block_fmt = cursor.blockFormat()
            block_fmt.setIndent(0)
            cursor.setBlockFormat(block_fmt)
        else:
            cursor.createList(QTextListFormat.ListDisc)

# ──────────────────────────────────────────────────────────────────────────────
# CUSTOM WIDGETS
# ──────────────────────────────────────────────────────────────────────────────

class DraggableTitleBar(QWidget):
    """Custom title bar that allows dragging frameless windows."""

    def __init__(self, window: QWidget, palette: Dict[str, QColor],
                 title: str = "", show_pin: bool = False,
                 on_pin_toggled: Callable = None,
                 on_new_note: Callable = None,
                 on_menu: Callable = None,
                 on_close: Callable = None,
                 parent=None):
        super().__init__(parent)
        self._window = window
        self._palette = palette
        self._drag_pos = None
        self.setFixedHeight(36)
        self.setStyleSheet(f"background-color: {palette['header'].name()};")

        layout = QHBoxLayout(self)
        layout.setContentsMargins(4, 0, 4, 0)
        layout.setSpacing(4)

        # Pin button
        if show_pin:
            self._pin_btn = QToolButton()
            self._pin_btn.setFixedSize(34, 36)
            self._pin_btn.setText("📌")
            self._pin_btn.setFont(QFont("", 14))
            self._pin_btn.setToolTip("Always on top")
            # Pin color matches note color (palette['body'])
            self._pin_btn.setStyleSheet(f"""
                QToolButton {{
                    color: {palette['body'].name()};
                    background: transparent;
                    border: none;
                    border-radius: 4px;
                }}
                QToolButton:hover {{
                    background-color: {palette['border'].name()};
                }}
            """)
            self._pin_btn.clicked.connect(lambda: on_pin_toggled() if on_pin_toggled else None)
            layout.addWidget(self._pin_btn)

        # New note button
        if on_new_note:
            btn = QToolButton()
            btn.setFixedSize(34, 36)
            btn.setText("+")
            btn.setFont(QFont("", 18, QFont.Bold))
            btn.setToolTip("New note")
            btn.setStyleSheet(f"""
                QToolButton {{
                    color: {palette['text'].name()};
                    background: transparent;
                    border: none;
                    border-radius: 4px;
                }}
                QToolButton:hover {{
                    background-color: {palette['border'].name()};
                }}
            """)
            btn.clicked.connect(on_new_note)
            layout.addWidget(btn)

        # Draggable spacer
        spacer = QWidget()
        spacer.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Expanding)
        spacer.mousePressEvent = self._mouse_press
        spacer.mouseMoveEvent = self._mouse_move
        spacer.mouseReleaseEvent = self._mouse_release
        layout.addWidget(spacer)

        # Settings button (⋮ three dots) - always black
        if on_menu:
            btn = QToolButton()
            btn.setFixedSize(34, 36)
            btn.setText("⋮")
            btn.setFont(QFont("", 16, QFont.Bold))
            btn.setToolTip("Settings")
            btn.setStyleSheet(f"""
                QToolButton {{
                    color: #000000;
                    background: transparent;
                    border: none;
                    border-radius: 4px;
                }}
                QToolButton:hover {{
                    background-color: {palette['border'].name()};
                }}
            """)
            btn.clicked.connect(lambda: on_menu(btn))
            layout.addWidget(btn)

        # Close button (✕ X) - always black
        if on_close:
            btn = QToolButton()
            btn.setFixedSize(34, 36)
            btn.setText("✕")
            btn.setFont(QFont("", 14, QFont.Bold))
            btn.setToolTip("Close")
            btn.setStyleSheet(f"""
                QToolButton {{
                    color: #000000;
                    background: transparent;
                    border: none;
                    border-radius: 4px;
                }}
                QToolButton:hover {{
                    background-color: {palette['border'].name()};
                }}
            """)
            btn.clicked.connect(on_close)
            layout.addWidget(btn)

    def _mouse_press(self, event: QMouseEvent):
        if event.button() == Qt.LeftButton:
            self._drag_pos = event.globalPosition().toPoint() - self._window.frameGeometry().topLeft()
            event.accept()

    def _mouse_move(self, event: QMouseEvent):
        if event.buttons() & Qt.LeftButton and self._drag_pos:
            self._window.move(event.globalPosition().toPoint() - self._drag_pos)
            event.accept()

    def _mouse_release(self, event: QMouseEvent):
        self._drag_pos = None
        event.accept()

    def update_pin_state(self, is_pinned: bool):
        if hasattr(self, '_pin_btn'):
            self._pin_btn.setToolTip("Unpin from top" if is_pinned else "Always on top")
            # Pin always uses note color (palette['body'])
            self._pin_btn.setStyleSheet(f"""
                QToolButton {{
                    color: {self._palette['body'].name()};
                    background: transparent;
                    border: none;
                    border-radius: 4px;
                }}
                QToolButton:hover {{
                    background-color: {self._palette['border'].name()};
                }}
            """)

class FormatToolbar(QWidget):
    """Bottom formatting toolbar for sticky note."""

    def __init__(self, editor: RichTextEdit, palette: Dict[str, QColor],
                 on_import_image: Callable, parent=None):
        super().__init__(parent)
        self._editor = editor
        self._palette = palette
        self.setFixedHeight(38)
        self.setStyleSheet(f"""
            background-color: {palette['body'].name()};
            border-top: 1px solid {palette['border'].name()};
        """)

        self._toolbar_layout = QHBoxLayout(self)
        self._toolbar_layout.setContentsMargins(4, 0, 4, 0)
        self._toolbar_layout.setSpacing(2)

        # Bold
        self._add_button("B", "Bold (Ctrl+B)", editor.toggle_bold,
                         lambda: editor.fontWeight() == QFont.Bold)
        # Italic
        self._add_button("I", "Italic (Ctrl+I)", editor.toggle_italic,
                         lambda: editor.fontItalic(), italic=True)
        # Underline
        self._add_button("U", "Underline (Ctrl+U)", editor.toggle_underline,
                         lambda: editor.fontUnderline(), underline=True)
        # Strikethrough
        self._add_button("ab", "Strikethrough", editor.toggle_strikeout,
                         lambda: editor.fontStrikeOut(), strike=True)
        # Bullet list
        btn = QToolButton()
        btn.setFixedSize(38, 38)
        btn.setIcon(self.style().standardIcon(QStyle.SP_FileDialogListView))
        btn.setToolTip("Toggle list")
        btn.clicked.connect(editor.toggle_bullet_list)
        self._toolbar_layout.addWidget(btn)
        # Import image - show "img" text
        btn = QToolButton()
        btn.setFixedSize(38, 38)
        btn.setText("img")
        btn.setFont(QFont("", 10, QFont.Bold))
        btn.setToolTip("Add image")
        btn.setStyleSheet(f"""
            QToolButton {{
                color: {self._palette['text'].name()};
                background: transparent;
                border: 1px solid {self._palette['border'].name()};
                border-radius: 4px;
            }}
            QToolButton:hover {{
                background-color: {self._palette['header'].name()};
            }}
            QToolButton:pressed {{
                background-color: {self._palette['border'].name()};
            }}
        """)
        btn.clicked.connect(on_import_image)
        self._toolbar_layout.addWidget(btn)

        self._toolbar_layout.addStretch()

    def _add_button(self, text: str, tooltip: str, callback: Callable,
                    is_active_fn: Callable, italic=False, underline=False, strike=False):
        btn = QToolButton()
        btn.setFixedSize(38, 38)
        btn.setText(text)
        btn.setToolTip(tooltip)
        font = QFont()
        if italic: font.setItalic(True)
        if underline: font.setUnderline(True)
        if strike: font.setStrikeOut(True)
        if text == "B": font.setBold(True)
        btn.setFont(font)
        btn.setStyleSheet(f"color: {self._palette['text'].name()}; background: transparent;")
        btn.clicked.connect(callback)
        self._toolbar_layout.addWidget(btn)

class NoteCard(QFrame):
    """Preview card in the notes list."""

    clicked = Signal(object)  # NoteModel
    delete_requested = Signal(object)  # NoteModel

    def __init__(self, note: NoteModel, palette: Dict[str, QColor], parent=None):
        super().__init__(parent)
        self._note = note
        self._palette = palette
        self.setFrameShape(QFrame.NoFrame)
        self.setCursor(Qt.PointingHandCursor)
        self.setSizePolicy(QSizePolicy.Policy.Expanding, QSizePolicy.Policy.Preferred)
        self.setStyleSheet(f"""
            QFrame {{
                background-color: {palette['body'].name()};
                border-radius: 3px;
                border-top: 3px solid {palette['header'].name()};
            }}
        """)
        self.setMinimumHeight(74)

        layout = QVBoxLayout(self)
        layout.setContentsMargins(14, 10, 14, 14)
        layout.setSpacing(2)

        # Timestamp
        time_label = QLabel(format_timestamp(note.updated_at))
        time_label.setAlignment(Qt.AlignRight)
        time_label.setStyleSheet(f"color: {palette['muted'].name()}; font-size: 11px;")
        layout.addWidget(time_label)

        # Preview text
        preview = note.plain_text.strip()
        is_empty = not preview
        text_label = QLabel(preview if preview else "Take a note...")
        text_label.setWordWrap(True)
        text_label.setMaximumHeight(52)
        text_label.setStyleSheet(f"""
            color: {palette['muted'].name() if is_empty else palette['text'].name()};
            font-size: 13.5px;
            line-height: 1.35;
            font-weight: {'normal' if is_empty else 'medium'};
        """)
        layout.addWidget(text_label)

        # Dog-ear for open notes
        if note.is_open:
            self._dog_ear = True
        else:
            self._dog_ear = False

    def paintEvent(self, event):
        super().paintEvent(event)
        if self._dog_ear:
            painter = QPainter(self)
            fold = 13
            # Cutout
            cutout = QPolygon([
                QPoint(self.width() - fold, self.height()),
                QPoint(self.width(), self.height()),
                QPoint(self.width(), self.height() - fold),
            ])
            painter.setBrush(QBrush(self.palette().color(QPalette.Window)))
            painter.setPen(Qt.NoPen)
            painter.drawPolygon(cutout)
            # Flap
            flap = QPolygon([
                QPoint(self.width() - fold, self.height()),
                QPoint(self.width() - fold, self.height() - fold),
                QPoint(self.width(), self.height() - fold),
            ])
            painter.setBrush(QBrush(self._palette['border']))
            painter.drawPolygon(flap)

    def mousePressEvent(self, event: QMouseEvent):
        if event.button() == Qt.LeftButton:
            self.clicked.emit(self._note)
        elif event.button() == Qt.RightButton:
            self._show_context_menu(event.globalPosition().toPoint())
        super().mousePressEvent(event)

    def _show_context_menu(self, pos: QPoint):
        menu = QMenu(self)
        open_action = menu.addAction("Open note")
        delete_action = menu.addAction("Delete note")
        delete_action.setIcon(self.style().standardIcon(QStyle.SP_TrashIcon))
        action = menu.exec(pos)
        if action == open_action:
            self.clicked.emit(self._note)
        elif action == delete_action:
            self.delete_requested.emit(self._note)

class ColorPickerDialog(QDialog):
    """Custom color picker with preset swatches + custom hex input."""

    color_selected = Signal(str)

    def __init__(self, current_hex: str, is_dark: bool, parent=None):
        super().__init__(parent)
        self.setWindowTitle("Note Color")
        self.setFixedWidth(320)
        self._current_hex = current_hex.upper()
        self._is_dark = is_dark

        # Theme colors
        if is_dark:
            bg = "#1E1E1E"
            fg = "#FFFFFF"
            input_bg = "#2D2D2D"
            border = "#444444"
            btn_bg = "#2D2D2D"
            btn_hover = "#3D3D3D"
        else:
            bg = "#FFFFFF"
            fg = "#000000"
            input_bg = "#F2F2F2"
            border = "#CCCCCC"
            btn_bg = "#F2F2F2"
            btn_hover = "#E0E0E0"

        self.setStyleSheet(f"""
            QDialog {{
                background-color: {bg};
                color: {fg};
            }}
            QLabel {{
                color: {fg};
            }}
            QLineEdit {{
                background-color: {input_bg};
                color: {fg};
                border: 1px solid {border};
                border-radius: 4px;
                padding: 6px;
            }}
            QPushButton {{
                background-color: {btn_bg};
                color: {fg};
                border: 1px solid {border};
                border-radius: 4px;
                padding: 6px 16px;
                min-width: 80px;
            }}
            QPushButton:hover {{
                background-color: {btn_hover};
            }}
            QDialogButtonBox QPushButton {{
                min-width: 80px;
            }}
        """)

        layout = QVBoxLayout(self)
        layout.setSpacing(12)
        layout.setContentsMargins(20, 20, 20, 20)

        # Preset swatches
        swatch_layout = QHBoxLayout()
        swatch_layout.setSpacing(6)
        for hex_color in PRESET_COLORS:
            btn = QPushButton()
            btn.setFixedSize(34, 34)
            text_color = '#000' if color_from_hex(hex_color).lightness() > 128 else '#FFF'
            btn.setStyleSheet(f"""
                QPushButton {{
                    background-color: {hex_color};
                    border: 2px solid {text_color};
                    border-radius: 4px;
                }}
                QPushButton:checked {{
                    border-color: #000;
                    border-width: 3px;
                }}
            """)
            btn.setCheckable(True)
            btn.setChecked(hex_color.upper() == self._current_hex)
            btn.clicked.connect(lambda _, h=hex_color: self._select_color(h))
            swatch_layout.addWidget(btn)
        swatch_layout.addStretch()
        layout.addLayout(swatch_layout)

        # Custom color
        custom_layout = QHBoxLayout()
        self._preview = QLabel()
        self._preview.setFixedSize(36, 36)
        self._preview.setStyleSheet(f"""
            background-color: {self._current_hex};
            border: 1px solid {border};
            border-radius: 4px;
        """)
        custom_layout.addWidget(self._preview)

        self._hex_input = QLineEdit(self._current_hex)
        self._hex_input.setPlaceholderText("#RRGGBB")
        self._hex_input.setMaxLength(7)
        self._hex_input.textChanged.connect(self._on_hex_changed)
        custom_layout.addWidget(self._hex_input)
        layout.addLayout(custom_layout)

        # Buttons
        btn_box = QDialogButtonBox(QDialogButtonBox.Ok | QDialogButtonBox.Cancel)
        btn_box.accepted.connect(self._accept)
        btn_box.rejected.connect(self.reject)
        layout.addWidget(btn_box)

    def _select_color(self, hex_color: str):
        self._current_hex = hex_color.upper()
        self._hex_input.setText(self._current_hex)
        self._update_preview()

    def _on_hex_changed(self, text: str):
        if text.startswith("#") and len(text) == 7:
            try:
                int(text[1:], 16)
                self._current_hex = text.upper()
                self._update_preview()
            except ValueError:
                pass

    def _update_preview(self):
        self._preview.setStyleSheet(f"""
            background-color: {self._current_hex};
            border: 1px solid #888;
            border-radius: 4px;
        """)

    def _accept(self):
        if self._current_hex.startswith("#") and len(self._current_hex) == 7:
            try:
                int(self._current_hex[1:], 16)
                self.color_selected.emit(self._current_hex)
                self.accept()
            except ValueError:
                pass

# ──────────────────────────────────────────────────────────────────────────────
# FLOATING STICKY NOTE WINDOW
# ──────────────────────────────────────────────────────────────────────────────

class StickyNoteWindow(QMainWindow):
    """Floating sticky note window with rich text editing."""

    note_changed = Signal(str)  # note_id
    note_closed = Signal(str)   # note_id
    note_deleted = Signal(str)  # note_id
    create_new_note = Signal(object)  # parent NoteModel
    open_notes_list = Signal()

    def __init__(self, note: NoteModel, repository: NoteRepository,
                 media: MediaService, parent=None):
        super().__init__(parent, Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint
                         if note.is_always_on_top else Qt.FramelessWindowHint)
        self._note = note
        self._repo = repository
        self._media = media
        self._palette = derive_palette(note.color_hex)
        self._is_focused = True
        self._is_deleting = False
        self._save_timer = QTimer()
        self._save_timer.setSingleShot(True)
        self._save_timer.timeout.connect(self._flush_save)
        self._original_content = note.content_json
        self._original_plain = note.plain_text

        self._setup_ui()
        self._restore_geometry()
        self._apply_palette()
        self._setup_shortcuts()

    def _setup_shortcuts(self):
        # Close window (Escape)
        QShortcut(QKeySequence("Escape"), self, self._handle_close)
        # New note (Ctrl+N)
        QShortcut(QKeySequence("Ctrl+N"), self, lambda: self.create_new_note.emit(self._note))
        # Toggle pin (Ctrl+Shift+P)
        QShortcut(QKeySequence("Ctrl+Shift+P"), self, self._toggle_pin)
        # Open notes list (Ctrl+Shift+L)
        QShortcut(QKeySequence("Ctrl+Shift+L"), self, self.open_notes_list.emit)
        # Delete note (Ctrl+Shift+D)
        QShortcut(QKeySequence("Ctrl+Shift+D"), self, self._handle_delete)

    def _setup_ui(self):
        # Central widget
        central = QWidget()
        self.setCentralWidget(central)
        layout = QVBoxLayout(central)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(0)

        # Header
        self._header = DraggableTitleBar(
            self, self._palette,
            show_pin=True,
            on_pin_toggled=self._toggle_pin,
            on_new_note=lambda: self.create_new_note.emit(self._note),
            on_menu=self._show_menu,
            on_close=self._handle_close,
        )
        layout.addWidget(self._header)

        # Editor
        self._editor = RichTextEdit(self._palette, self._media, self._note.id)
        self._editor.set_html(self._note.content_json)
        self._editor.contentChanged.connect(self._schedule_save)
        layout.addWidget(self._editor, 1)

        # Toolbar
        self._toolbar = FormatToolbar(
            self._editor, self._palette,
            on_import_image=self._import_image,
        )
        layout.addWidget(self._toolbar)

        # Window setup
        self.setMinimumSize(NOTE_MIN_WIDTH, NOTE_MIN_HEIGHT)
        if self._note.pos_x is not None and self._note.pos_y is not None:
            self.move(int(self._note.pos_x), int(self._note.pos_y))
        self.resize(int(self._note.width), int(self._note.height))

        # Focus handling
        self.installEventFilter(self)

    def _apply_palette(self):
        p = self._palette
        self.setStyleSheet(f"""
            QMainWindow {{
                background-color: {p['body'].name()};
                border: 1px solid {p['border'].name()};
            }}
        """)
        self._header.setStyleSheet(f"background-color: {p['header'].name()};")
        self._editor.setStyleSheet(f"""
            QTextEdit {{
                background-color: {p['body'].name()};
                color: {p['text'].name()};
                border: none;
                font-size: 15px;
                line-height: 1.4;
            }}
        """)
        self._toolbar.setStyleSheet(f"""
            background-color: {p['body'].name()};
            border-top: 1px solid {p['border'].name()};
        """)

    def refresh_theme(self):
        """Call when app theme changes to update this window's styling."""
        self._palette = derive_palette(self._note.color_hex)
        self._apply_palette()
        # Refresh editor
        self._editor.setStyleSheet(f"""
            QTextEdit {{
                background-color: {self._palette['body'].name()};
                color: {self._palette['text'].name()};
                border: none;
                font-size: 15px;
                line-height: 1.4;
                padding: 8px;
            }}
            QTextEdit::viewport {{
                background-color: {self._palette['body'].name()};
                border: none;
            }}
        """)
        # Refresh toolbar
        self._toolbar.setStyleSheet(f"""
            background-color: {self._palette['body'].name()};
            border-top: 1px solid {self._palette['border'].name()};
        """)
        # Refresh toolbar buttons
        for i in range(self._toolbar._toolbar_layout.count()):
            widget = self._toolbar._toolbar_layout.itemAt(i).widget()
            if isinstance(widget, QToolButton):
                widget.setStyleSheet(f"""
                    QToolButton {{
                        color: {self._palette['text'].name()};
                        background: transparent;
                        border: none;
                        border-radius: 4px;
                    }}
                    QToolButton:hover {{
                        background-color: {self._palette['header'].name()};
                    }}
                    QToolButton:pressed {{
                        background-color: {self._palette['border'].name()};
                    }}
                """)
        # Refresh header buttons
        self._header.setStyleSheet(f"background-color: {self._palette['header'].name()};")
        if hasattr(self._header, '_pin_btn'):
            self._header._pin_btn.setStyleSheet(f"""
                QToolButton {{
                    color: {self._palette['text'].name()};
                    background: transparent;
                    border: none;
                    border-radius: 4px;
                }}
                QToolButton:hover {{
                    background-color: {self._palette['border'].name()};
                }}
            """)

    def _restore_geometry(self):
        if self._note.pos_x is not None and self._note.pos_y is not None:
            self.move(int(self._note.pos_x), int(self._note.pos_y))
        self.resize(int(self._note.width), int(self._note.height))

    def _schedule_save(self):
        self._save_timer.start(AUTO_SAVE_DEBOUNCE_MS)

    def _flush_save(self):
        if self._is_deleting:
            return
        html = self._editor.get_html()
        plain = self._editor.get_plain_text()
        if html != self._note.content_json or plain != self._note.plain_text:
            self._repo.update_content(self._note.id, html, plain)
            self._note = self._note.__class__(
                **{**self._note.__dict__, "content_json": html, "plain_text": plain,
                   "updated_at": int(datetime.now().timestamp() * 1000)})
            self.note_changed.emit(self._note.id)

    def _toggle_pin(self):
        new_state = not self._note.is_always_on_top
        self.setWindowFlag(Qt.WindowStaysOnTopHint, new_state)
        self.show()  # Re-apply flags
        self._repo.update_always_on_top(self._note.id, new_state)
        self._note = self._note.__class__(**{**self._note.__dict__, "is_always_on_top": new_state})
        self._header.update_pin_state(new_state)
        self.note_changed.emit(self._note.id)

    def _show_menu(self, anchor: QWidget):
        menu = QMenu(self)
        # Color submenu
        color_menu = menu.addMenu("Color")
        for hex_color in PRESET_COLORS:
            action = color_menu.addAction(hex_color)
            action.setCheckable(True)
            action.setChecked(hex_color.upper() == self._note.color_hex.upper())
            action.triggered.connect(lambda _, h=hex_color: self._change_color(h))
        color_menu.addSeparator()
        custom_action = color_menu.addAction("Custom color...")
        custom_action.triggered.connect(self._pick_custom_color)

        menu.addSeparator()
        list_action = menu.addAction("Notes list")
        list_action.triggered.connect(self.open_notes_list.emit)
        delete_action = menu.addAction("Delete note")
        delete_action.setIcon(self.style().standardIcon(QStyle.SP_TrashIcon))
        delete_action.triggered.connect(self._handle_delete)
        menu.exec(anchor.mapToGlobal(QPoint(0, anchor.height())))

    def _change_color(self, hex_color: str):
        self._repo.update_color(self._note.id, hex_color)
        self._note = self._note.__class__(**{**self._note.__dict__, "color_hex": hex_color})
        self._palette = derive_palette(hex_color)
        self._apply_palette()
        self.note_changed.emit(self._note.id)

    def _pick_custom_color(self):
        is_dark = self._palette['body'].lightness() < 128
        dialog = ColorPickerDialog(self._note.color_hex, is_dark, self)
        dialog.color_selected.connect(self._change_color)
        dialog.exec()

    def _import_image(self):
        path, _ = QFileDialog.getOpenFileName(
            self, "Insert Image", "",
            "Images (*.png *.jpg *.jpeg *.gif *.bmp *.webp)")
        if path:
            relative = self._media.import_image(self._note.id, path)
            absolute = self._media.resolve_image(relative)
            self._editor._insert_image_at_cursor(str(absolute))
            self._schedule_save()

    def _handle_close(self):
        if self._is_note_empty():
            self._is_deleting = True
            self._save_timer.stop()
            self._flush_save()
            self.note_deleted.emit(self._note.id)
            self.close()
            return

        self._flush_save()
        self._repo.update_open_state(self._note.id, False)
        self.note_changed.emit(self._note.id)
        self.note_closed.emit(self._note.id)
        self.close()

    def _handle_delete(self):
        reply = QMessageBox.question(
            self, "Delete note?",
            "This note and any imported images inside it will be permanently deleted.",
            QMessageBox.Yes | QMessageBox.No, QMessageBox.No)
        if reply == QMessageBox.Yes:
            self._is_deleting = True
            self._save_timer.stop()
            self.note_deleted.emit(self._note.id)
            self.close()

    def _is_note_empty(self) -> bool:
        plain = self._editor.get_plain_text()
        if plain:
            return False
        # Check for images in HTML
        html = self._editor.get_html()
        return "<img" not in html.lower()

    def closeEvent(self, event: QCloseEvent):
        if not self._is_deleting:
            self._flush_save()
            self._repo.update_window_bounds(
                self._note.id, self.x(), self.y(), self.width(), self.height())
        event.accept()

    def eventFilter(self, obj, event):
        if event.type() == QEvent.Type.WindowActivate:
            if not self._is_focused:
                self._is_focused = True
                self._header.show()
                self._toolbar.show()
        elif event.type() == QEvent.Type.WindowDeactivate:
            if self._is_focused:
                self._is_focused = False
                self._flush_save()
                # Hide header/toolbar when unfocused (optional - keep for now)
        return super().eventFilter(obj, event)

# ──────────────────────────────────────────────────────────────────────────────
# MAIN NOTES LIST WINDOW
# ──────────────────────────────────────────────────────────────────────────────

class NotesListWindow(QMainWindow):
    """Main window showing list of all notes."""

    def __init__(self, repository: NoteRepository, media: MediaService,
                 settings: SettingsService, parent=None):
        super().__init__(parent, Qt.FramelessWindowHint)
        self._repo = repository
        self._media = media
        self._settings = settings
        self._theme_mode = settings.load_theme_mode()  # light, dark, system
        self._note_windows: Dict[str, StickyNoteWindow] = {}
        self._search_query = ""

        self._setup_ui()
        self._apply_theme()
        self._load_notes()

        # Restore open notes on startup
        self._restore_open_notes()

        # System tray
        self._setup_tray()

        # Keyboard shortcuts
        self._setup_shortcuts()

    def _setup_shortcuts(self):
        QShortcut(QKeySequence("Ctrl+N"), self, self._create_note)
        QShortcut(QKeySequence("Ctrl+F"), self, lambda: self._search.setFocus())
        QShortcut(QKeySequence("Escape"), self, self.hide)

    def _setup_ui(self):
        self.setWindowTitle(APP_NAME)
        self.resize(LIST_WINDOW_WIDTH, LIST_WINDOW_HEIGHT)
        self.setMinimumSize(280, 420)

        central = QWidget()
        self.setCentralWidget(central)
        layout = QVBoxLayout(central)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.setSpacing(0)

        # Custom title bar
        self._title_bar = self._create_title_bar()
        layout.addWidget(self._title_bar)

        # App title
        self._title_label = QLabel(APP_NAME)
        self._title_label.setAlignment(Qt.AlignLeft | Qt.AlignVCenter)
        layout.addWidget(self._title_label)

        # Search bar
        self._search = QLineEdit()
        self._search.setPlaceholderText("Search...")
        self._search.setClearButtonEnabled(True)
        self._search.textChanged.connect(self._on_search_changed)
        self._search.setStyleSheet("""
            QLineEdit {
                padding: 10px 12px;
                margin: 0 16px 14px 16px;
                border: none;
                border-radius: 2px;
                font-size: 14px;
            }
        """)
        layout.addWidget(self._search)

        # Notes list
        self._list = QListWidget()
        self._list.setFrameShape(QFrame.NoFrame)
        self._list.setHorizontalScrollBarPolicy(Qt.ScrollBarAlwaysOff)
        self._list.setSpacing(10)
        self._list.setResizeMode(QListView.Adjust)  # Items fill viewport width
        self._list.setUniformItemSizes(False)
        self._list.setStyleSheet("""
            QListWidget { background: transparent; border: none; }
            QListWidget::item { border: none; }
        """)
        layout.addWidget(self._list, 1)

        # Draggable title bar
        self._drag_pos = None

    def _create_title_bar(self) -> QWidget:
        bar = QWidget()
        bar.setFixedHeight(40)
        bar.setStyleSheet("background: transparent;")
        bar.mousePressEvent = self._title_mouse_press
        bar.mouseMoveEvent = self._title_mouse_move
        bar.mouseReleaseEvent = self._title_mouse_release

        layout = QHBoxLayout(bar)
        layout.setContentsMargins(8, 0, 8, 0)
        layout.setSpacing(4)

        # New note button
        self._new_note_btn = QToolButton()
        self._new_note_btn.setFixedSize(34, 34)
        self._new_note_btn.setText("+")
        self._new_note_btn.setFont(QFont("", 18, QFont.Bold))
        self._new_note_btn.setToolTip("New note (Ctrl+N)")
        self._new_note_btn.clicked.connect(self._create_note)
        layout.addWidget(self._new_note_btn)

        layout.addStretch()

        # Settings (⋮ three dots) - theme aware
        self._settings_btn = QToolButton()
        self._settings_btn.setFixedSize(34, 34)
        self._settings_btn.setText("⋮")
        self._settings_btn.setFont(QFont("", 16, QFont.Bold))
        self._settings_btn.setToolTip("Settings")
        self._settings_btn.clicked.connect(self._show_settings)
        layout.addWidget(self._settings_btn)

        # Close (✕ X) - theme aware
        self._close_btn = QToolButton()
        self._close_btn.setFixedSize(34, 34)
        self._close_btn.setText("✕")
        self._close_btn.setFont(QFont("", 14, QFont.Bold))
        self._close_btn.setToolTip("Close to tray")
        self._close_btn.clicked.connect(self.hide)
        layout.addWidget(self._close_btn)

        return bar

    def _title_mouse_press(self, event: QMouseEvent):
        if event.button() == Qt.LeftButton:
            self._drag_pos = event.globalPosition().toPoint() - self.frameGeometry().topLeft()
            event.accept()

    def _title_mouse_move(self, event: QMouseEvent):
        if event.buttons() & Qt.LeftButton and self._drag_pos:
            self.move(event.globalPosition().toPoint() - self._drag_pos)
            event.accept()

    def _title_mouse_release(self, event: QMouseEvent):
        self._drag_pos = None
        event.accept()

    def _apply_theme(self):
        is_dark = self._theme_mode == "dark" or (
            self._theme_mode == "system" and
            QApplication.instance().palette().color(QPalette.Window).lightness() < 128)

        if is_dark:
            bg = "#1E1E1E"
            fg = "#FFFFFF"
            search_bg = "#2D2D2D"
            icon_color = "#B0B0B0"
        else:
            bg = "#FFFFFF"
            fg = "#000000"
            search_bg = "#F2F2F2"
            icon_color = "#888888"

        self.setStyleSheet(f"""
            QMainWindow {{
                background-color: {bg};
                border: 1px solid {icon_color};
            }}
            QLabel {{
                color: {fg};
            }}
            QLineEdit {{
                background-color: {search_bg};
                color: {fg};
                border: none;
                border-radius: 2px;
                padding: 10px 12px;
                margin: 0 16px 14px 16px;
                font-size: 14px;
            }}
            QToolButton {{
                color: {fg};
                background: transparent;
                border: none;
                border-radius: 4px;
            }}
            QToolButton:hover {{
                background-color: {icon_color}44;
            }}
            QToolButton:pressed {{
                background-color: {icon_color}66;
            }}
        """)

        # Update title label
        if hasattr(self, '_title_label'):
            self._title_label.setStyleSheet(f"font-size: 18px; font-weight: 700; padding: 12px 16px 8px 16px; color: {fg};")
        
        # Update title bar buttons
        for btn in [getattr(self, '_new_note_btn', None), getattr(self, '_settings_btn', None), getattr(self, '_close_btn', None)]:
            if btn:
                btn.setStyleSheet(f"""
                    QToolButton {{
                        color: {fg};
                        background: transparent;
                        border: none;
                        border-radius: 4px;
                    }}
                    QToolButton:hover {{
                        background-color: {icon_color}44;
                    }}
                    QToolButton:pressed {{
                        background-color: {icon_color}66;
                    }}
                """)

    def _load_notes(self):
        notes = self._repo.search_notes(self._search_query) if self._search_query else self._repo.get_all_notes()
        self._list.clear()
        for note in notes:
            palette = derive_palette(note.color_hex)
            card = NoteCard(note, palette)
            card.clicked.connect(self._open_note)
            card.delete_requested.connect(self._delete_note)
            item = QListWidgetItem()
            item.setSizeHint(card.sizeHint())
            self._list.addItem(item)
            self._list.setItemWidget(item, card)

    def _on_search_changed(self, text: str):
        self._search_query = text
        self._load_notes()

    def _create_note(self):
        note = self._repo.create_note(is_open=True)
        self._open_note_window(note)
        self._load_notes()

    def _open_note(self, note: NoteModel):
        self._open_note_window(note)
        self._load_notes()

    def _open_note_window(self, note: NoteModel):
        if note.id in self._note_windows:
            win = self._note_windows[note.id]
            win.show()
            win.raise_()
            win.activateWindow()
            return

        win = StickyNoteWindow(note, self._repo, self._media)
        win.note_changed.connect(lambda nid: self._load_notes())
        win.note_closed.connect(lambda nid: self._note_windows.pop(nid, None))
        win.note_deleted.connect(lambda nid: self._note_windows.pop(nid, None))
        win.create_new_note.connect(self._create_note_from_parent)
        win.open_notes_list.connect(self.show)
        win.show()
        self._note_windows[note.id] = win

    def _create_note_from_parent(self, parent_note: NoteModel):
        pos_x = parent_note.pos_x or self.x()
        pos_y = parent_note.pos_y or self.y()
        if pos_x is not None and pos_y is not None:
            pos_x += NEW_NOTE_OFFSET
            pos_y += NEW_NOTE_OFFSET
        note = self._repo.create_note(color_hex=parent_note.color_hex,
                                       pos_x=pos_x, pos_y=pos_y, is_open=True)
        self._open_note_window(note)
        self._load_notes()

    def _delete_note(self, note: NoteModel):
        reply = QMessageBox.question(
            self, "Delete note?",
            "This note and any imported images inside it will be permanently deleted.",
            QMessageBox.Yes | QMessageBox.No, QMessageBox.No)
        if reply == QMessageBox.Yes:
            if note.id in self._note_windows:
                self._note_windows[note.id].close()
            self._repo.delete_note(note.id)
            self._load_notes()

    def _show_settings(self):
        is_dark = self._theme_mode == "dark" or (
            self._theme_mode == "system" and
            QApplication.instance().palette().color(QPalette.Window).lightness() < 128)
        dialog = SettingsDialog(self._theme_mode, is_dark, self)
        dialog.theme_changed.connect(self._on_theme_changed)
        dialog.exec()

    def _on_theme_changed(self, mode: str):
        self._theme_mode = mode
        self._settings.save_theme_mode(mode)
        self._apply_theme()
        # Update all open note windows
        for win in self._note_windows.values():
            win.refresh_theme()

    def _restore_open_notes(self):
        open_notes = self._repo.get_open_notes()
        for note in open_notes:
            self._open_note_window(note)

    def _setup_tray(self):
        self._tray = QSystemTrayIcon(self)
        app_icon = get_app_icon()
        if not app_icon.isNull():
            self._tray.setIcon(app_icon)
        else:
            self._tray.setIcon(self.style().standardIcon(QStyle.SP_FileIcon))
        self._tray.setToolTip(APP_NAME)

        tray_menu = QMenu()
        show_action = tray_menu.addAction("Show Notes List")
        show_action.triggered.connect(self.show)
        tray_menu.addSeparator()
        new_action = tray_menu.addAction("New Note")
        new_action.triggered.connect(self._create_note)
        tray_menu.addSeparator()
        quit_action = tray_menu.addAction("Quit")
        quit_action.triggered.connect(QApplication.instance().quit)

        self._tray.setContextMenu(tray_menu)
        self._tray.activated.connect(self._tray_activated)
        self._tray.show()

    def _tray_activated(self, reason):
        if reason == QSystemTrayIcon.Trigger:
            self.show()

    def closeEvent(self, event: QCloseEvent):
        # Hide to tray instead of closing
        event.ignore()
        self.hide()
        self._tray.showMessage(APP_NAME, "Running in system tray",
                               QSystemTrayIcon.Information, 2000)

class SettingsDialog(QDialog):
    def __init__(self, current_mode: str, is_dark: bool, parent=None):
        super().__init__(parent)
        self.setWindowTitle("Settings")
        self.setFixedWidth(300)
        self._mode = current_mode
        self._is_dark = is_dark

        # Theme colors
        if is_dark:
            bg = "#1E1E1E"
            fg = "#FFFFFF"
            btn_bg = "#2D2D2D"
            btn_hover = "#3D3D3D"
            border = "#444444"
        else:
            bg = "#FFFFFF"
            fg = "#000000"
            btn_bg = "#F2F2F2"
            btn_hover = "#E0E0E0"
            border = "#CCCCCC"

        self.setStyleSheet(f"""
            QDialog {{
                background-color: {bg};
                color: {fg};
            }}
            QLabel {{
                color: {fg};
            }}
            QRadioButton {{
                color: {fg};
                spacing: 8px;
            }}
            QRadioButton::indicator {{
                width: 16px;
                height: 16px;
                border: 2px solid {border};
                border-radius: 8px;
                background-color: {bg};
            }}
            QRadioButton::indicator:checked {{
                border-color: #4F46E5;
                background-color: #4F46E5;
            }}
            QDialogButtonBox QPushButton {{
                background-color: {btn_bg};
                color: {fg};
                border: 1px solid {border};
                border-radius: 4px;
                padding: 6px 16px;
                min-width: 80px;
            }}
            QDialogButtonBox QPushButton:hover {{
                background-color: {btn_hover};
            }}
        """)

        layout = QVBoxLayout(self)
        layout.setSpacing(12)
        layout.setContentsMargins(20, 20, 20, 20)

        title_label = QLabel("<b>Color mode</b>")
        title_label.setStyleSheet(f"color: {fg}; font-size: 14px;")
        layout.addWidget(title_label)

        self._group = QButtonGroup(self)
        for mode, label in [("light", "Light"), ("dark", "Dark"), ("system", "Use system setting")]:
            rb = QRadioButton(label)
            rb.setProperty("mode", mode)
            if mode == current_mode:
                rb.setChecked(True)
            self._group.addButton(rb)
            layout.addWidget(rb)

        btn_box = QDialogButtonBox(QDialogButtonBox.Close)
        btn_box.rejected.connect(self.accept)
        layout.addWidget(btn_box)

        self._group.buttonClicked.connect(self._on_clicked)

    theme_changed = Signal(str)

    def _on_clicked(self, btn):
        self._mode = btn.property("mode")
        self.theme_changed.emit(self._mode)

# ──────────────────────────────────────────────────────────────────────────────
# APPLICATION ENTRY POINT
# ──────────────────────────────────────────────────────────────────────────────

def get_app_icon() -> QIcon:
    """Load the app icon from icon.ico (Windows) or icon.png (macOS/Linux)."""
    base_dir = Path(getattr(sys, "_MEIPASS", Path(__file__).resolve().parent))
    candidates = ("icon.ico", "icon.png") if sys.platform == "win32" else ("icon.png", "icon.ico")
    for name in candidates:
        icon_path = base_dir / name
        if icon_path.exists():
            icon = QIcon(str(icon_path))
            if not icon.isNull():
                return icon
    return QIcon()

def main():
    # High DPI support (Qt 6+ handles this automatically)
    QApplication.setHighDpiScaleFactorRoundingPolicy(
        Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)

    app = QApplication(sys.argv)
    app.setApplicationName(APP_NAME)
    app.setOrganizationName(ORG_NAME)
    app.setQuitOnLastWindowClosed(False)  # Keep running in tray

    app_icon = get_app_icon()
    if not app_icon.isNull():
        app.setWindowIcon(app_icon)

    # Initialize services
    db = Database()
    media = MediaService(db)
    repo = NoteRepository(db, media)
    settings = SettingsService()

    # Create main window
    main_window = NotesListWindow(repo, media, settings)
    main_window.show()

    # Handle command line args for opening specific note (for multi-process support)
    if len(sys.argv) > 1:
        # Could implement --note <id> --port <ipc> for multi-process like Flutter version
        pass

    sys.exit(app.exec())

if __name__ == "__main__":
    main()