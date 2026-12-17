import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'package:file_picker/file_picker.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_quill/flutter_quill.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:window_manager/window_manager.dart';
import '../../app/constants.dart';
import '../../app/theme.dart';
import '../../data/media_service.dart';
import '../../data/note_model.dart';
import '../../data/providers.dart';
import '../notes_list/delete_confirm_dialog.dart';
import 'format_toolbar.dart';
import 'note_header.dart';
import 'note_menu.dart';

/// Floating sticky note window:
/// - Auto-hides header and bottom formatting toolbar when unfocused
/// - Stores rich text + inline image paths as Quill Delta JSON in SQLite
/// - Debounces auto-save while typing and flushes on blur/close
/// - Closing an empty note (no text and no images) deletes it automatically
class StickyNoteWindow extends ConsumerStatefulWidget {
  const StickyNoteWindow({
    super.key,
    required this.initialNote,
    required this.onCreateNoteFromParent,
    required this.onOpenNotesList,
    required this.onCloseNoteWindow,
    required this.onDeleteNote,
    required this.onNoteChanged,
  });

  final NoteModel initialNote;
  final Future<void> Function(NoteModel parentNote) onCreateNoteFromParent;
  final Future<void> Function() onOpenNotesList;
  final Future<void> Function(String noteId) onCloseNoteWindow;
  final Future<void> Function(String noteId) onDeleteNote;
  final Future<void> Function(String noteId) onNoteChanged;

  @override
  ConsumerState<StickyNoteWindow> createState() => _StickyNoteWindowState();
}

class _StickyNoteWindowState extends ConsumerState<StickyNoteWindow>
    with WindowListener {
  late NoteModel _note;
  late QuillController _quillController;
  final FocusNode _editorFocusNode = FocusNode();
  final ScrollController _scrollController = ScrollController();

  bool _isFocused = true;
  bool _isDeleting = false;
  Timer? _saveDebounce;
  StreamSubscription<DocChange>? _docSub;

  @override
  void initState() {
    super.initState();
    _note = widget.initialNote;
    _quillController = _buildController(_note.contentJson);

    _docSub = _quillController.document.changes.listen((_) {
      _scheduleAutoSave();
    });

    windowManager.addListener(this);
  }

  QuillController _buildController(String deltaJson) {
    try {
      final decoded = jsonDecode(deltaJson) as List<dynamic>;
      return QuillController(
        document: Document.fromJson(decoded),
        selection: const TextSelection.collapsed(offset: 0),
      );
    } catch (_) {
      return QuillController.basic();
    }
  }

  @override
  void dispose() {
    windowManager.removeListener(this);
    _saveDebounce?.cancel();
    _docSub?.cancel();
    if (!_isDeleting) {
      _flushSaveNow();
    }
    _quillController.dispose();
    _editorFocusNode.dispose();
    _scrollController.dispose();
    super.dispose();
  }

  // --- WindowListener callbacks ---

  @override
  void onWindowFocus() {
    if (mounted) setState(() => _isFocused = true);
  }

  @override
  void onWindowBlur() {
    if (!_isDeleting) {
      _flushSaveNow();
    }
    if (mounted) setState(() => _isFocused = false);
  }

  // --- Persistence helpers ---

  bool _isNoteEmpty() {
    final plain = _quillController.document.toPlainText().trim();
    if (plain.isNotEmpty) return false;

    final ops = _quillController.document.toDelta().toJson();
    for (final op in ops) {
      if (op['insert'] is Map) {
        return false; // Contains an embedded image or block.
      }
    }
    return true;
  }

  void _scheduleAutoSave() {
    _saveDebounce?.cancel();
    _saveDebounce = Timer(AppConstants.autoSaveDebounce, _flushSaveNow);
  }

  Future<void> _flushSaveNow() async {
    if (_isDeleting) return;
    _saveDebounce?.cancel();
    final repo = ref.read(noteRepositoryProvider);
    final json = jsonEncode(_quillController.document.toDelta().toJson());
    final plain = _quillController.document.toPlainText().trimRight();

    if (json == _note.contentJson && plain == _note.plainText) return;

    await repo.updateContent(
      id: _note.id,
      contentJson: json,
      plainText: plain,
    );
    _note = _note.copyWith(
      contentJson: json,
      plainText: plain,
      updatedAt: DateTime.now().millisecondsSinceEpoch,
    );
    await widget.onNoteChanged(_note.id);
  }

  // --- Actions ---

  Future<void> _toggleAlwaysOnTop() async {
    final next = !_note.isAlwaysOnTop;
    await windowManager.setAlwaysOnTop(next);
    await ref
        .read(noteRepositoryProvider)
        .updateAlwaysOnTop(id: _note.id, isAlwaysOnTop: next);
    setState(() => _note = _note.copyWith(isAlwaysOnTop: next));
  }

  Future<void> _changeColor(String hex) async {
    await ref
        .read(noteRepositoryProvider)
        .updateColor(id: _note.id, colorHex: hex);
    setState(() => _note = _note.copyWith(colorHex: hex));
    await widget.onNoteChanged(_note.id);
  }

  Future<void> _importImage() async {
    final result = await FilePicker.platform.pickFiles(type: FileType.image);
    final pickedPath = result?.files.single.path;
    if (pickedPath == null) return;

    final relativePath = await ref.read(mediaServiceProvider).importImage(
          noteId: _note.id,
          sourceFile: File(pickedPath),
        );

    final index = _quillController.selection.baseOffset < 0
        ? _quillController.document.length - 1
        : _quillController.selection.baseOffset;

    _quillController.document.insert(index, BlockEmbed.image(relativePath));
    _quillController.updateSelection(
      TextSelection.collapsed(offset: index + 1),
      ChangeSource.local,
    );
    await _flushSaveNow();
  }

  Future<void> _handleClose() async {
    if (_isNoteEmpty()) {
      _isDeleting = true;
      _saveDebounce?.cancel();
      await widget.onDeleteNote(_note.id);
      return;
    }

    await _flushSaveNow();
    await ref
        .read(noteRepositoryProvider)
        .updateOpenState(id: _note.id, isOpen: false);
    await widget.onNoteChanged(_note.id);
    await widget.onCloseNoteWindow(_note.id);
  }

  Future<void> _handleDelete() async {
    final confirmed = await showDeleteNoteDialog(context);
    if (!confirmed) return;
    _isDeleting = true;
    _saveDebounce?.cancel();
    await widget.onDeleteNote(_note.id);
  }

  @override
  Widget build(BuildContext context) {
    final palette = NotePalette.fromHex(_note.colorHex);
    final mediaService = ref.watch(mediaServiceProvider);

    return Scaffold(
      backgroundColor: palette.body,
      body: Column(
        children: [
          if (_isFocused)
            NoteHeader(
              palette: palette,
              isAlwaysOnTop: _note.isAlwaysOnTop,
              onTogglePin: _toggleAlwaysOnTop,
              onNewNote: () => widget.onCreateNoteFromParent(_note),
              onOpenMenu: (btnCtx) => showNoteOverflowMenu(
                anchorContext: btnCtx,
                currentColorHex: _note.colorHex,
                onColorSelected: _changeColor,
                onOpenNotesList: widget.onOpenNotesList,
                onDeleteNote: _handleDelete,
              ),
              onClose: _handleClose,
            ),
          Expanded(
            child: Padding(
              padding: EdgeInsets.fromLTRB(
                14,
                _isFocused ? 10 : 18,
                14,
                10,
              ),
              child: QuillEditor.basic(
                controller: _quillController,
                focusNode: _editorFocusNode,
                scrollController: _scrollController,
                config: QuillEditorConfig(
                  placeholder: 'Take a note...',
                  expands: true,
                  embedBuilders: [
                    _LocalImageEmbedBuilder(mediaService: mediaService),
                  ],
                  customStyles: DefaultStyles(
                    paragraph: DefaultTextBlockStyle(
                      TextStyle(
                        fontSize: 15,
                        height: 1.4,
                        color: palette.text,
                      ),
                      const HorizontalSpacing(0, 0),
                      const VerticalSpacing(2, 2),
                      const VerticalSpacing(0, 0),
                      null,
                    ),
                    placeHolder: DefaultTextBlockStyle(
                      TextStyle(
                        fontSize: 15,
                        color: palette.mutedText,
                      ),
                      const HorizontalSpacing(0, 0),
                      const VerticalSpacing(0, 0),
                      const VerticalSpacing(0, 0),
                      null,
                    ),
                  ),
                ),
              ),
            ),
          ),
          if (_isFocused)
            FormatToolbar(
              controller: _quillController,
              palette: palette,
              onImportImage: _importImage,
            ),
        ],
      ),
    );
  }
}

/// Resolves relative image paths (`images/<note_id>/<uuid>.<ext>`) stored in
/// Delta JSON into real local files inside the app's support directory.
class _LocalImageEmbedBuilder extends EmbedBuilder {
  _LocalImageEmbedBuilder({required this.mediaService});

  final MediaService mediaService;

  @override
  String get key => BlockEmbed.imageType;

  @override
  Widget build(
    BuildContext context,
    EmbedContext embedContext,
  ) {
    final relativePath = embedContext.node.value.data as String;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 6),
      child: FutureBuilder<File>(
        future: mediaService.resolveImageFile(relativePath),
        builder: (context, snapshot) {
          if (!snapshot.hasData) {
            return const SizedBox(height: 80);
          }
          return ClipRRect(
            borderRadius: BorderRadius.circular(4),
            child: Image.file(
              snapshot.data!,
              fit: BoxFit.contain,
              errorBuilder: (_, __, ___) => const Text('[Image missing]'),
            ),
          );
        },
      ),
    );
  }
}
