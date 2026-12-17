import 'package:material_ui/material_ui.dart';

/// App-wide constants and defaults for Fero Stickies.
class AppConstants {
  AppConstants._();

  static const String appName = 'Fero Stickies';
  static const String databaseFileName = 'fero_stickies.sqlite';
  static const String imagesFolderName = 'images';

  // Auto-save debounce after the user stops typing.
  static const Duration autoSaveDebounce = Duration(milliseconds: 400);

  // Default window dimensions (logical pixels).
  static const double listWindowWidth = 340;
  static const double listWindowHeight = 620;

  static const double noteDefaultWidth = 320;
  static const double noteDefaultHeight = 320;
  static const double noteMinWidth = 220;
  static const double noteMinHeight = 180;

  // Cascade offset when creating a new note from an existing note (+).
  static const double newNoteOffset = 28;

  // Empty Quill Delta JSON document.
  static const String emptyDeltaJson = '[{"insert":"\\n"}]';

  /// 7 preset sticky note colors matching Microsoft Sticky Notes.
  /// Stored as #RRGGBB hex strings.
  static const List<String> presetColorHexes = [
    '#FFF7B1', // Yellow (default)
    '#CFF5C7', // Green
    '#FFCFE3', // Pink
    '#E1CFFF', // Purple
    '#C4EAFF', // Blue
    '#E6E6E6', // Light Gray
    '#5C5C5C', // Charcoal / Dark Gray
  ];

  static const String defaultNoteColorHex = '#FFF7B1';

  /// Parses a #RRGGBB or #AARRGGBB hex string into a [Color].
  static Color colorFromHex(String hex) {
    final cleaned = hex.replaceAll('#', '').trim();
    if (cleaned.length == 6) {
      return Color(int.parse('FF$cleaned', radix: 16));
    }
    if (cleaned.length == 8) {
      return Color(int.parse(cleaned, radix: 16));
    }
    return const Color(0xFFFFF7B1);
  }

  /// Converts a [Color] to an uppercase #RRGGBB string.
  static String colorToHex(Color color) {
    final value = color.toARGB32() & 0x00FFFFFF;
    return '#${value.toRadixString(16).padLeft(6, '0').toUpperCase()}';
  }
}
