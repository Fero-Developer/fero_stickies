import '../app/constants.dart';

/// Represents a single sticky note stored in SQLite.
class NoteModel {
  final String id;

  /// Quill Delta JSON representing rich text, lists, and relative image paths.
  final String contentJson;

  /// Plain-text mirror of [contentJson] for fast search and list card previews.
  final String plainText;

  /// #RRGGBB hex color string.
  final String colorHex;

  /// Whether this note's floating window stays above other windows.
  final bool isAlwaysOnTop;

  /// Whether this note is currently open in a floating desktop window.
  final bool isOpen;

  /// Last saved window geometry (nullable until the window is moved/resized).
  final double? posX;
  final double? posY;
  final double width;
  final double height;

  /// Unix timestamps in milliseconds.
  final int createdAt;
  final int updatedAt;

  const NoteModel({
    required this.id,
    required this.contentJson,
    required this.plainText,
    required this.colorHex,
    this.isAlwaysOnTop = false,
    this.isOpen = true,
    this.posX,
    this.posY,
    this.width = AppConstants.noteDefaultWidth,
    this.height = AppConstants.noteDefaultHeight,
    required this.createdAt,
    required this.updatedAt,
  });

  NoteModel copyWith({
    String? id,
    String? contentJson,
    String? plainText,
    String? colorHex,
    bool? isAlwaysOnTop,
    bool? isOpen,
    double? posX,
    double? posY,
    double? width,
    double? height,
    int? createdAt,
    int? updatedAt,
  }) {
    return NoteModel(
      id: id ?? this.id,
      contentJson: contentJson ?? this.contentJson,
      plainText: plainText ?? this.plainText,
      colorHex: colorHex ?? this.colorHex,
      isAlwaysOnTop: isAlwaysOnTop ?? this.isAlwaysOnTop,
      isOpen: isOpen ?? this.isOpen,
      posX: posX ?? this.posX,
      posY: posY ?? this.posY,
      width: width ?? this.width,
      height: height ?? this.height,
      createdAt: createdAt ?? this.createdAt,
      updatedAt: updatedAt ?? this.updatedAt,
    );
  }

  Map<String, Object?> toMap() {
    return {
      'id': id,
      'content_json': contentJson,
      'plain_text': plainText,
      'color_hex': colorHex,
      'is_always_on_top': isAlwaysOnTop ? 1 : 0,
      'is_open': isOpen ? 1 : 0,
      'pos_x': posX,
      'pos_y': posY,
      'width': width,
      'height': height,
      'created_at': createdAt,
      'updated_at': updatedAt,
    };
  }

  factory NoteModel.fromMap(Map<String, Object?> map) {
    return NoteModel(
      id: map['id'] as String,
      contentJson: map['content_json'] as String,
      plainText: map['plain_text'] as String,
      colorHex: map['color_hex'] as String,
      isAlwaysOnTop: (map['is_always_on_top'] as int) == 1,
      isOpen: (map['is_open'] as int) == 1,
      posX: (map['pos_x'] as num?)?.toDouble(),
      posY: (map['pos_y'] as num?)?.toDouble(),
      width: (map['width'] as num?)?.toDouble() ?? AppConstants.noteDefaultWidth,
      height: (map['height'] as num?)?.toDouble() ?? AppConstants.noteDefaultHeight,
      createdAt: map['created_at'] as int,
      updatedAt: map['updated_at'] as int,
    );
  }
}
