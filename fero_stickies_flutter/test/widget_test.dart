import 'package:flutter_test/flutter_test.dart';
import 'package:fero_stickies/app/constants.dart';
import 'package:fero_stickies/data/note_model.dart';

void main() {
  test('NoteModel round-trips to/from SQLite map', () {
    const note = NoteModel(
      id: 'test-1',
      contentJson: AppConstants.emptyDeltaJson,
      plainText: 'Hello Fero Stickies',
      colorHex: AppConstants.defaultNoteColorHex,
      isAlwaysOnTop: true,
      isOpen: false,
      posX: 120,
      posY: 240,
      width: 300,
      height: 320,
      createdAt: 1000,
      updatedAt: 2000,
    );

    final decoded = NoteModel.fromMap(note.toMap());
    expect(decoded.id, note.id);
    expect(decoded.plainText, note.plainText);
    expect(decoded.colorHex, note.colorHex);
    expect(decoded.isAlwaysOnTop, isTrue);
    expect(decoded.isOpen, isFalse);
    expect(decoded.posX, 120);
    expect(decoded.posY, 240);
  });
}
