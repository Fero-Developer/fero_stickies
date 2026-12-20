import 'dart:io';
import 'package:path/path.dart' as p;
import 'package:path_provider/path_provider.dart';
import 'package:sqflite_common_ffi/sqflite_ffi.dart';
import '../app/constants.dart';

/// Singleton SQLite database manager configured with WAL mode
/// for safe concurrent access across multiple floating note windows.
class AppDatabase {
  AppDatabase._();

  static final AppDatabase instance = AppDatabase._();
  static Database? _db;

  /// Returns the app's local support directory (where DB and images live).
  Future<Directory> getAppDataDir() async {
    final dir = await getApplicationSupportDirectory();
    if (!await dir.exists()) {
      await dir.create(recursive: true);
    }
    return dir;
  }

  /// Opens (or returns the already-open) SQLite database.
  Future<Database> get database async {
    if (_db != null && _db!.isOpen) {
      return _db!;
    }
    _db = await _initDatabase();
    return _db!;
  }

  Future<Database> _initDatabase() async {
    sqfliteFfiInit();
    final dbFactory = databaseFactoryFfi;

    final dataDir = await getAppDataDir();
    final dbPath = p.join(dataDir.path, AppConstants.databaseFileName);

    return dbFactory.openDatabase(
      dbPath,
      options: OpenDatabaseOptions(
        version: 1,
        onConfigure: (db) async {
          // WAL mode lets multiple note windows read/write safely.
          await db.execute('PRAGMA journal_mode = WAL;');
          await db.execute('PRAGMA busy_timeout = 5000;');
          await db.execute('PRAGMA foreign_keys = ON;');
        },
        onCreate: (db, version) async {
          await db.execute('''
            CREATE TABLE notes (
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
          ''');

          await db.execute(
            'CREATE INDEX idx_notes_updated_at ON notes (updated_at DESC);',
          );
        },
      ),
    );
  }

  Future<void> close() async {
    await _db?.close();
    _db = null;
  }
}
