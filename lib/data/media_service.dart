import 'dart:io';
import 'package:path/path.dart' as p;
import 'package:uuid/uuid.dart';
import '../app/constants.dart';
import 'database.dart';

/// Manages imported images on disk under:
/// `<app_data>/images/<note_id>/<uuid>.<ext>`
///
/// Only relative paths (e.g. `images/<note_id>/<uuid>.png`) are stored
/// inside a note's Delta JSON so the database stays small and portable.
class MediaService {
  MediaService({
    AppDatabase? database,
    Uuid? uuid,
  })  : _database = database ?? AppDatabase.instance,
        _uuid = uuid ?? const Uuid();

  final AppDatabase _database;
  final Uuid _uuid;

  /// Copies [sourceFile] into the note's managed media folder and returns
  /// its relative path (POSIX-style forward slashes).
  Future<String> importImage({
    required String noteId,
    required File sourceFile,
  }) async {
    final dataDir = await _database.getAppDataDir();
    final noteImagesDir = Directory(
      p.join(dataDir.path, AppConstants.imagesFolderName, noteId),
    );

    if (!await noteImagesDir.exists()) {
      await noteImagesDir.create(recursive: true);
    }

    final ext = p.extension(sourceFile.path).toLowerCase();
    final safeExt = ext.isEmpty ? '.png' : ext;
    final fileName = '${_uuid.v4()}$safeExt';
    final destPath = p.join(noteImagesDir.path, fileName);

    await sourceFile.copy(destPath);

    return '${AppConstants.imagesFolderName}/$noteId/$fileName';
  }

  /// Resolves a stored relative path into an absolute [File] on disk.
  Future<File> resolveImageFile(String relativePath) async {
    final dataDir = await _database.getAppDataDir();
    final segments = relativePath.split('/');
    return File(p.joinAll([dataDir.path, ...segments]));
  }

  /// Deletes all images belonging to [noteId]. Safe to call even if none exist.
  Future<void> deleteImagesForNote(String noteId) async {
    final dataDir = await _database.getAppDataDir();
    final noteImagesDir = Directory(
      p.join(dataDir.path, AppConstants.imagesFolderName, noteId),
    );

    if (await noteImagesDir.exists()) {
      await noteImagesDir.delete(recursive: true);
    }
  }
}
