import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../data/note_model.dart';
import '../../data/note_repository.dart';
import '../../data/providers.dart';

class NotesListState {
  final List<NoteModel> notes;
  final String searchQuery;
  final bool isLoading;

  const NotesListState({
    this.notes = const [],
    this.searchQuery = '',
    this.isLoading = true,
  });

  NotesListState copyWith({
    List<NoteModel>? notes,
    String? searchQuery,
    bool? isLoading,
  }) {
    return NotesListState(
      notes: notes ?? this.notes,
      searchQuery: searchQuery ?? this.searchQuery,
      isLoading: isLoading ?? this.isLoading,
    );
  }
}

class NotesListController extends StateNotifier<NotesListState> {
  NotesListController(this._repo) : super(const NotesListState()) {
    loadNotes();
  }

  final NoteRepository _repo;

  Future<void> loadNotes() async {
    state = state.copyWith(isLoading: true);
    final items = state.searchQuery.trim().isEmpty
        ? await _repo.getAllNotes()
        : await _repo.searchNotes(state.searchQuery);
    state = state.copyWith(notes: items, isLoading: false);
  }

  Future<void> setSearchQuery(String query) async {
    state = state.copyWith(searchQuery: query);
    final items = await _repo.searchNotes(query);
    state = state.copyWith(notes: items, isLoading: false);
  }

  Future<NoteModel> createNote({String? colorHex}) async {
    final note = await _repo.createNote(colorHex: colorHex, isOpen: true);
    await loadNotes();
    return note;
  }

  Future<void> setNoteOpen(String id, bool isOpen) async {
    await _repo.updateOpenState(id: id, isOpen: isOpen);
    await loadNotes();
  }

  Future<void> deleteNote(String id) async {
    await _repo.deleteNote(id);
    await loadNotes();
  }
}

final notesListProvider =
    StateNotifierProvider<NotesListController, NotesListState>((ref) {
  return NotesListController(ref.watch(noteRepositoryProvider));
});
