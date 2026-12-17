import 'dart:convert';
import 'dart:io';
import 'package:material_ui/material_ui.dart';
import 'package:window_manager/window_manager.dart';
import '../app/constants.dart';
import '../app/theme.dart';
import '../data/note_model.dart';
import '../data/note_repository.dart';

class _OpenNoteHandle {
  _OpenNoteHandle({required this.pid, this.controlPort});

  final int pid;
  int? controlPort;
}

/// Multi-process window manager & lightweight localhost IPC service.
///
/// Each floating sticky note runs in its own OS process:
///   `fero_stickies.exe --note <noteId> --port <ipcPort>`
///
/// Notes register their own tiny control port back with the main window so
/// clicking an open note in the list focuses it and deleting it closes it.
class WindowSyncService {
  WindowSyncService({required this.repository});

  final NoteRepository repository;

  /// Active child note processes keyed by `noteId`.
  final Map<String, _OpenNoteHandle> _openNotes = {};

  ServerSocket? _server;
  int? _ipcPort;

  /// Starts the loopback TCP server in the main Notes List process.
  Future<void> startMainIpcServer({
    required Future<void> Function() onNotesChanged,
    required Future<void> Function() onShowMainList,
  }) async {
    if (_server != null) return;

    _server = await ServerSocket.bind(InternetAddress.loopbackIPv4, 0);
    _ipcPort = _server!.port;

    _server!.listen((socket) {
      socket
          .cast<List<int>>()
          .transform(utf8.decoder)
          .transform(const LineSplitter())
          .listen(
        (line) async {
          if (line.trim().isEmpty) return;
          try {
            final msg = jsonDecode(line) as Map<String, dynamic>;
            final method = msg['method'] as String?;
            final args = (msg['args'] is Map)
                ? Map<String, dynamic>.from(msg['args'] as Map)
                : <String, dynamic>{};

            await _handleMessage(
              method: method,
              args: args,
              onNotesChanged: onNotesChanged,
              onShowMainList: onShowMainList,
            );
          } catch (_) {
            // Ignore malformed IPC lines.
          }
        },
        onError: (_) {},
      );
    });
  }

  Future<void> _handleMessage({
    required String? method,
    required Map<String, dynamic> args,
    required Future<void> Function() onNotesChanged,
    required Future<void> Function() onShowMainList,
  }) async {
    switch (method) {
      case 'register_note':
        final noteId = args['noteId'] as String?;
        final port = (args['port'] as num?)?.toInt();
        final pid = (args['pid'] as num?)?.toInt();
        if (noteId != null) {
          final existing = _openNotes[noteId];
          if (existing != null) {
            existing.controlPort = port;
          } else if (pid != null) {
            _openNotes[noteId] = _OpenNoteHandle(pid: pid, controlPort: port);
          }
        }
        break;

      case 'note_changed':
        await onNotesChanged();
        break;

      case 'open_list':
        await onShowMainList();
        break;

      case 'create_note':
        final colorHex = args['colorHex'] as String?;
        final note = await repository.createNote(
          colorHex: colorHex,
          isOpen: true,
        );
        await openNoteWindow(note);
        await onNotesChanged();
        break;

      case 'close_note':
        final noteId = args['noteId'] as String?;
        if (noteId != null) {
          _openNotes.remove(noteId);
          await repository.updateOpenState(id: noteId, isOpen: false);
          await onNotesChanged();
        }
        break;

      case 'delete_note':
        final noteId = args['noteId'] as String?;
        if (noteId != null) {
          await deleteNoteAndWindow(noteId);
          await onNotesChanged();
        }
        break;
    }
  }

  /// Opens a floating note window, or focuses it if it is already open.
  Future<void> openNoteWindow(NoteModel note) async {
    final existing = _openNotes[note.id];
    if (existing != null) {
      final focused = await _sendToPort(existing.controlPort, 'focus');
      if (focused) {
        return;
      }
      // Existing process is gone — clean up and relaunch below.
      _openNotes.remove(note.id);
    }

    if (!note.isOpen) {
      await repository.updateOpenState(id: note.id, isOpen: true);
    }

    final args = <String>['--note', note.id];
    if (_ipcPort != null) {
      args.addAll(['--port', '$_ipcPort']);
    }

    final process = await Process.start(
      Platform.resolvedExecutable,
      args,
      mode: ProcessStartMode.detached,
    );
    _openNotes[note.id] = _OpenNoteHandle(pid: process.pid);
  }

  /// Closes the floating note window for [noteId] (if open) and deletes it.
  Future<void> deleteNoteAndWindow(String noteId) async {
    final handle = _openNotes.remove(noteId);
    if (handle != null) {
      final closedGracefully = await _sendToPort(handle.controlPort, 'close');
      if (!closedGracefully) {
        Process.killPid(handle.pid);
      }
    }
    await repository.deleteNote(noteId);
  }

  /// Closes the IPC server when the main app exits.
  Future<void> dispose() async {
    await _server?.close();
    _server = null;
  }

  static Future<bool> _sendToPort(
    int? port,
    String method, [
    Map<String, dynamic>? arguments,
  ]) async {
    if (port == null) return false;
    try {
      final socket = await Socket.connect(
        InternetAddress.loopbackIPv4,
        port,
        timeout: const Duration(milliseconds: 300),
      );
      final payload = jsonEncode({
        'method': method,
        'args': arguments ?? {},
      });
      socket.writeln(payload);
      await socket.flush();
      await socket.close();
      return true;
    } catch (_) {
      return false;
    }
  }

  /// Sends a lightweight IPC message from a note process to the main list process.
  static Future<void> notifyMain(
    int? ipcPort,
    String method, [
    Map<String, dynamic>? arguments,
  ]) async {
    await _sendToPort(ipcPort, method, arguments);
  }

  /// Starts a tiny loopback control server inside a note process so the main
  /// list window can focus or close this note cleanly.
  static Future<ServerSocket> startNoteControlServer({
    required Future<void> Function() onFocus,
    required Future<void> Function() onClose,
  }) async {
    final server = await ServerSocket.bind(InternetAddress.loopbackIPv4, 0);
    server.listen((socket) {
      socket
          .cast<List<int>>()
          .transform(utf8.decoder)
          .transform(const LineSplitter())
          .listen(
        (line) async {
          if (line.trim().isEmpty) return;
          try {
            final msg = jsonDecode(line) as Map<String, dynamic>;
            final method = msg['method'] as String?;
            if (method == 'focus') {
              await onFocus();
            } else if (method == 'close') {
              await onClose();
            }
          } catch (_) {}
        },
        onError: (_) {},
      );
    });
    return server;
  }
}

/// Configures the frameless main "Fero Stickies" list window.
Future<void> configureMainWindow() async {
  await windowManager.ensureInitialized();
  const options = WindowOptions(
    size: Size(AppConstants.listWindowWidth, AppConstants.listWindowHeight),
    minimumSize: Size(280, 420),
    center: true,
    title: AppConstants.appName,
    titleBarStyle: TitleBarStyle.hidden,
    backgroundColor: Color(0x00000000),
  );
  await windowManager.waitUntilReadyToShow(options, () async {
    await windowManager.show();
    await windowManager.focus();
  });
}

/// Configures a standalone floating sticky note process window.
/// Uses default size & centered placement (no window-bounds persistence).
Future<void> configureNoteWindow(NoteModel note) async {
  await windowManager.ensureInitialized();
  final palette = NotePalette.fromHex(note.colorHex);
  final options = WindowOptions(
    size: const Size(
      AppConstants.noteDefaultWidth,
      AppConstants.noteDefaultHeight,
    ),
    minimumSize: const Size(
      AppConstants.noteMinWidth,
      AppConstants.noteMinHeight,
    ),
    center: true,
    title: AppConstants.appName,
    titleBarStyle: TitleBarStyle.hidden,
    alwaysOnTop: note.isAlwaysOnTop,
    backgroundColor: palette.body,
  );
  await windowManager.waitUntilReadyToShow(options, () async {
    await windowManager.show();
    await windowManager.focus();
  });
}
