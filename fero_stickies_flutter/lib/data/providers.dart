import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'database.dart';
import 'media_service.dart';
import 'note_repository.dart';
import 'settings_service.dart';

final appDatabaseProvider = Provider<AppDatabase>((ref) {
  return AppDatabase.instance;
});

final mediaServiceProvider = Provider<MediaService>((ref) {
  return MediaService(database: ref.watch(appDatabaseProvider));
});

final noteRepositoryProvider = Provider<NoteRepository>((ref) {
  return NoteRepository(
    database: ref.watch(appDatabaseProvider),
    mediaService: ref.watch(mediaServiceProvider),
  );
});

final settingsServiceProvider = Provider<SettingsService>((ref) {
  return SettingsService();
});

/// Manages Light / Dark / System theme mode with persistence.
class ThemeModeNotifier extends StateNotifier<ThemeMode> {
  ThemeModeNotifier(this._settings) : super(ThemeMode.system) {
    _load();
  }

  final SettingsService _settings;

  Future<void> _load() async {
    state = await _settings.loadThemeMode();
  }

  Future<void> setThemeMode(ThemeMode mode) async {
    state = mode;
    await _settings.saveThemeMode(mode);
  }
}

final themeModeProvider =
    StateNotifierProvider<ThemeModeNotifier, ThemeMode>((ref) {
  return ThemeModeNotifier(ref.watch(settingsServiceProvider));
});
