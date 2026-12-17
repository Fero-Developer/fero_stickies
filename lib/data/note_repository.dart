import 'package:uuid/uuid.dart';
import '../app/constants.dart';
import 'database.dart';
import 'media_service.dart';
import 'note_model.dart';

/// Repository handling all CRUD, search, and window-state persistence for notes.
class NoteRepository {
  NoteRepository({
    AppDatabase? database,
    MediaService? mediaService,
    Uuid? uuid,
  })  : _database = database ?? AppDatabase.instance,
        _mediaService = mediaService ?? MediaService(database: database),
        _uuid = uuid ?? const Uuid();

  final AppDatabase _database;
  final MediaService _mediaService;
  final Uuid _uuid;

  /// Creates a new note, optionally inheriting [colorHex] and offset bounds.
  Future<NoteModel> createNote({
    String? colorHex,
    double? posX,
    double? posY,
    bool isOpen = true,
  }) async {
    final db = await _database.database;
    final now = DateTime.now().millisecondsSinceEpoch;

    final note = NoteModel(
      id: _uuid.v4(),
      contentJson: AppConstants.emptyDeltaJson,
      plainText: '',
      colorHex: colorHex ?? AppConstants.defaultNoteColorHex,
      isAlwaysOnTop: false,
      isOpen: isOpen,
      posX: posX,
      posY: posY,
      width: AppConstants.noteDefaultWidth,
      height: AppConstants.noteDefaultHeight,
      createdAt: now,
      updatedAt: now,
    );

    await db.insert('notes', note.toMap());
    return note;
  }

  /// Returns all notes ordered by most recently updated first.
  Future<List<NoteModel>> getAllNotes() async {
    final db = await _database.database;
    final rows = await db.query('notes', orderBy: 'updated_at DESC');
    return rows.map(NoteModel.fromMap).toList();
  }

  /// Returns only notes whose floating windows should be open.
  Future<List<NoteModel>> getOpenNotes() async {
    final db = await _database.database;
    final rows = await db.query(
      'notes',
      where: 'is_open = 1',
      orderBy: 'updated_at DESC',
    );
    return rows.map(NoteModel.fromMap).toList();
  }

  /// Fetches a single note by [id], or null if it does not exist.
  Future<NoteModel?> getNoteById(String id) async {
    final db = await _database.database;
    final rows = await db.query(
      'notes',
      where: 'id = ?',
      whereArgs: [id],
      limit: 1,
    );
    if (rows.isEmpty) return null;
    return NoteModel.fromMap(rows.first);
  }

  /// Case-insensitive substring search against `plain_text`.
  Future<List<NoteModel>> searchNotes(String query) async {
    final trimmed = query.trim();
    if (trimmed.isEmpty) {
      return getAllNotes();
    }
    final db = await _database.database;
    final rows = await db.query(
      'notes',
      where: 'plain_text LIKE ? COLLATE NOCASE',
      whereArgs: ['%$trimmed%'],
      orderBy: 'updated_at DESC',
    );
    return rows.map(NoteModel.fromMap).toList();
  }

  /// Saves updated rich text content and its plain-text mirror.
  Future<void> updateContent({
    required String id,
    required String contentJson,
    required String plainText,
  }) async {
    final db = await _database.database;
    final now = DateTime.now().millisecondsSinceEpoch;
    await db.update(
      'notes',
      {
        'content_json': contentJson,
        'plain_text': plainText,
        'updated_at': now,
      },
      where: 'id = ?',
      whereArgs: [id],
    );
  }

  /// Updates the note's background color hex.
  Future<void> updateColor({
    required String id,
    required String colorHex,
  }) async {
    final db = await _database.database;
    final now = DateTime.now().millisecondsSinceEpoch;
    await db.update(
      'notes',
      {
        'color_hex': colorHex,
        'updated_at': now,
      },
      where: 'id = ?',
      whereArgs: [id],
    );
  }

  /// Updates per-note always-on-top preference.
  Future<void> updateAlwaysOnTop({
    required String id,
    required bool isAlwaysOnTop,
  }) async {
    final db = await _database.database;
    await db.update(
      'notes',
      {'is_always_on_top': isAlwaysOnTop ? 1 : 0},
      where: 'id = ?',
      whereArgs: [id],
    );
  }

  /// Marks a note window as open or closed (without deleting the note).
  Future<void> updateOpenState({
    required String id,
    required bool isOpen,
  }) async {
    final db = await _database.database;
    await db.update(
      'notes',
      {'is_open': isOpen ? 1 : 0},
      where: 'id = ?',
      whereArgs: [id],
    );
  }

  /// Saves the floating window's position and size.
  Future<void> updateWindowBounds({
    required String id,
    required double posX,
    required double posY,
    required double width,
    required double height,
  }) async {
    final db = await _database.database;
    await db.update(
      'notes',
      {
        'pos_x': posX,
        'pos_y': posY,
        'width': width,
        'height': height,
      },
      where: 'id = ?',
      whereArgs: [id],
    );
  }

  /// Permanently deletes a note and its managed images folder.
  Future<void> deleteNote(String id) async {
    final db = await _database.database;
    await db.delete('notes', where: 'id = ?', whereArgs: [id]);
    await _mediaService.deleteImagesForNote(id);
  }
}
