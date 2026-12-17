import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:window_manager/window_manager.dart';
import '../../app/constants.dart';
import '../../data/note_model.dart';
import 'delete_confirm_dialog.dart';
import 'note_card.dart';
import 'notes_list_controller.dart';
import 'settings_dialog.dart';

/// Main "Sticky Notes" list window:
/// - Top bar: [+]  [Settings gear] [×]
/// - Title: "Sticky Notes"
/// - Search input
/// - Scrollable list of note preview cards
class NotesListWindow extends ConsumerStatefulWidget {
  const NotesListWindow({
    super.key,
    required this.onOpenNote,
    required this.onCreateNote,
    required this.onDeleteNote,
    required this.onCloseListWindow,
  });

  final Future<void> Function(NoteModel note) onOpenNote;
  final Future<void> Function() onCreateNote;
  final Future<void> Function(String noteId) onDeleteNote;
  final Future<void> Function() onCloseListWindow;

  @override
  ConsumerState<NotesListWindow> createState() => _NotesListWindowState();
}

class _NotesListWindowState extends ConsumerState<NotesListWindow> {
  final _searchController = TextEditingController();

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  Future<void> _handleDelete(NoteModel note) async {
    final confirmed = await showDeleteNoteDialog(context);
    if (!confirmed) return;
    await widget.onDeleteNote(note.id);
    if (mounted) {
      await ref.read(notesListProvider.notifier).loadNotes();
    }
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(notesListProvider);
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final searchBg =
        isDark ? const Color(0xFF2D2D2D) : const Color(0xFFF2F2F2);
    final iconColor = isDark ? Colors.white70 : Colors.black54;

    return Scaffold(
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Frameless draggable top bar: [+] ... [Settings] [×]
          DragToMoveArea(
            child: SizedBox(
              height: 40,
              child: Row(
                children: [
                  _HeaderIconButton(
                    icon: Icons.add,
                    tooltip: 'New note',
                    color: iconColor,
                    onPressed: widget.onCreateNote,
                  ),
                  const Spacer(),
                  _HeaderIconButton(
                    icon: Icons.settings_outlined,
                    tooltip: 'Settings',
                    color: iconColor,
                    onPressed: () {
                      showDialog<void>(
                        context: context,
                        builder: (_) => const SettingsDialog(),
                      );
                    },
                  ),
                  _HeaderIconButton(
                    icon: Icons.close,
                    tooltip: 'Close notes list',
                    color: iconColor,
                    onPressed: widget.onCloseListWindow,
                  ),
                ],
              ),
            ),
          ),

          // Title
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 4, 16, 12),
            child: Text(
              AppConstants.appName,
              style: theme.textTheme.headlineSmall?.copyWith(
                fontWeight: FontWeight.w700,
              ),
            ),
          ),

          // Search bar
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 0, 16, 14),
            child: TextField(
              controller: _searchController,
              onChanged: (value) {
                ref.read(notesListProvider.notifier).setSearchQuery(value);
              },
              decoration: InputDecoration(
                hintText: 'Search...',
                isDense: true,
                filled: true,
                fillColor: searchBg,
                contentPadding: const EdgeInsets.symmetric(
                  horizontal: 12,
                  vertical: 10,
                ),
                border: OutlineInputBorder(
                  borderRadius: BorderRadius.circular(2),
                  borderSide: BorderSide.none,
                ),
                suffixIcon: state.searchQuery.isEmpty
                    ? Icon(Icons.search, size: 18, color: iconColor)
                    : IconButton(
                        icon: Icon(Icons.close, size: 18, color: iconColor),
                        onPressed: () {
                          _searchController.clear();
                          ref
                              .read(notesListProvider.notifier)
                              .setSearchQuery('');
                        },
                      ),
              ),
            ),
          ),

          // Notes list
          Expanded(
            child: state.isLoading
                ? const Center(child: CircularProgressIndicator())
                : state.notes.isEmpty
                    ? Center(
                        child: Text(
                          state.searchQuery.isEmpty
                              ? 'No notes yet. Click + to create one.'
                              : 'No matching notes.',
                          style: theme.textTheme.bodyMedium?.copyWith(
                            color: iconColor,
                          ),
                        ),
                      )
                    : ListView.builder(
                        padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
                        itemCount: state.notes.length,
                        itemBuilder: (context, index) {
                          final note = state.notes[index];
                          return NoteCard(
                            note: note,
                            onTap: () => widget.onOpenNote(note),
                            onDelete: () => _handleDelete(note),
                          );
                        },
                      ),
          ),
        ],
      ),
    );
  }
}

class _HeaderIconButton extends StatelessWidget {
  const _HeaderIconButton({
    required this.icon,
    required this.tooltip,
    required this.color,
    required this.onPressed,
  });

  final IconData icon;
  final String tooltip;
  final Color color;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return IconButton(
      icon: Icon(icon, size: 20, color: color),
      tooltip: tooltip,
      splashRadius: 18,
      onPressed: onPressed,
    );
  }
}
