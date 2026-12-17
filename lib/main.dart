import 'dart:io';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_quill/flutter_quill.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:window_manager/window_manager.dart';
import 'app/constants.dart';
import 'app/theme.dart';
import 'data/database.dart';
import 'data/note_model.dart';
import 'data/note_repository.dart';
import 'data/providers.dart';
import 'features/notes_list/list_window.dart';
import 'features/notes_list/notes_list_controller.dart';
import 'features/sticky_note/note_window.dart';
import 'services/window_sync.dart';

String? _argValue(List<String> args, String flag) {
  final idx = args.indexOf(flag);
  if (idx != -1 && idx + 1 < args.length) {
    return args[idx + 1];
  }
  return null;
}

Future<void> main(List<String> args) async {
  WidgetsFlutterBinding.ensureInitialized();

  // Standalone floating sticky note process:
  //   fero_stickies.exe --note <noteId> --port <ipcPort>
  final noteId = _argValue(args, '--note');
  if (noteId != null) {
    final ipcPort = int.tryParse(_argValue(args, '--port') ?? '');
    final repo = NoteRepository(database: AppDatabase.instance);
    final note = await repo.getNoteById(noteId);

    if (note == null) {
      exit(0);
    }

    await configureNoteWindow(note);
    runApp(
      ProviderScope(
        child: _StickyNoteApp(
          initialNote: note,
          ipcPort: ipcPort,
        ),
      ),
    );
    return;
  }

  // Primary "Fero Stickies" list window process.
  await configureMainWindow();
  runApp(const ProviderScope(child: _MainListApp()));
}

class _MainListApp extends ConsumerStatefulWidget {
  const _MainListApp();

  @override
  ConsumerState<_MainListApp> createState() => _MainListAppState();
}

class _MainListAppState extends ConsumerState<_MainListApp> {
  late final WindowSyncService _windowSync;

  @override
  void initState() {
    super.initState();
    _windowSync = WindowSyncService(
      repository: ref.read(noteRepositoryProvider),
    );

    _windowSync.startMainIpcServer(
      onNotesChanged: () async {
        if (mounted) {
          await ref.read(notesListProvider.notifier).loadNotes();
        }
      },
      onShowMainList: () async {
        await windowManager.show();
        await windowManager.focus();
      },
    );
  }

  @override
  void dispose() {
    _windowSync.dispose();
    super.dispose();
  }

  Future<void> _createAndOpenNote() async {
    final note = await ref.read(notesListProvider.notifier).createNote();
    await _windowSync.openNoteWindow(note);
  }

  Future<void> _openNote(NoteModel note) async {
    await _windowSync.openNoteWindow(note);
    await ref.read(notesListProvider.notifier).loadNotes();
  }

  Future<void> _deleteNote(String noteId) async {
    await _windowSync.deleteNoteAndWindow(noteId);
    await ref.read(notesListProvider.notifier).loadNotes();
  }

  @override
  Widget build(BuildContext context) {
    final themeMode = ref.watch(themeModeProvider);

    return MaterialApp(
      title: AppConstants.appName,
      debugShowCheckedModeBanner: false,
      theme: AppTheme.light(),
      darkTheme: AppTheme.dark(),
      themeMode: themeMode,
      localizationsDelegates: FlutterQuillLocalizations.localizationsDelegates,
      supportedLocales: FlutterQuillLocalizations.supportedLocales,
      home: NotesListWindow(
        onOpenNote: _openNote,
        onCreateNote: _createAndOpenNote,
        onDeleteNote: _deleteNote,
        onCloseListWindow: () async {
          await windowManager.close();
        },
      ),
    );
  }
}

class _StickyNoteApp extends ConsumerStatefulWidget {
  const _StickyNoteApp({
    required this.initialNote,
    required this.ipcPort,
  });

  final NoteModel initialNote;
  final int? ipcPort;

  @override
  ConsumerState<_StickyNoteApp> createState() => _StickyNoteAppState();
}

class _StickyNoteAppState extends ConsumerState<_StickyNoteApp> {
  ServerSocket? _controlServer;

  @override
  void initState() {
    super.initState();
    _initControlServer();
  }

  Future<void> _initControlServer() async {
    final server = await WindowSyncService.startNoteControlServer(
      onFocus: () async {
        await windowManager.show();
        await windowManager.focus();
      },
      onClose: () async {
        await windowManager.close();
      },
    );
    _controlServer = server;

    await WindowSyncService.notifyMain(widget.ipcPort, 'register_note', {
      'noteId': widget.initialNote.id,
      'port': server.port,
      'pid': pid,
    });
  }

  @override
  void dispose() {
    _controlServer?.close();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final themeMode = ref.watch(themeModeProvider);

    return MaterialApp(
      title: AppConstants.appName,
      debugShowCheckedModeBanner: false,
      theme: AppTheme.light(),
      darkTheme: AppTheme.dark(),
      themeMode: themeMode,
      localizationsDelegates: FlutterQuillLocalizations.localizationsDelegates,
      supportedLocales: FlutterQuillLocalizations.supportedLocales,
      home: StickyNoteWindow(
        initialNote: widget.initialNote,
        onCreateNoteFromParent: (parent) async {
          await WindowSyncService.notifyMain(widget.ipcPort, 'create_note', {
            'colorHex': parent.colorHex,
          });
        },
        onOpenNotesList: () =>
            WindowSyncService.notifyMain(widget.ipcPort, 'open_list'),
        onNoteChanged: (_) =>
            WindowSyncService.notifyMain(widget.ipcPort, 'note_changed'),
        onCloseNoteWindow: (noteId) async {
          await WindowSyncService.notifyMain(
            widget.ipcPort,
            'close_note',
            {'noteId': noteId},
          );
          await windowManager.close();
        },
        onDeleteNote: (noteId) async {
          await WindowSyncService.notifyMain(
            widget.ipcPort,
            'delete_note',
            {'noteId': noteId},
          );
          await windowManager.close();
        },
      ),
    );
  }
}
