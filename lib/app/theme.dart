import 'package:material_ui/material_ui.dart';
import 'constants.dart';

/// App-level Light / Dark themes and per-note color palette derivation.
class AppTheme {
  AppTheme._();

  static ThemeData light() {
    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.light,
      scaffoldBackgroundColor: Colors.white,
      colorScheme: ColorScheme.fromSeed(
        seedColor: const Color(0xFF4F46E5),
        brightness: Brightness.light,
      ),
      appBarTheme: const AppBarTheme(
        backgroundColor: Colors.white,
        foregroundColor: Colors.black87,
        elevation: 0,
      ),
    );
  }

  static ThemeData dark() {
    return ThemeData(
      useMaterial3: true,
      brightness: Brightness.dark,
      scaffoldBackgroundColor: const Color(0xFF1E1E1E),
      colorScheme: ColorScheme.fromSeed(
        seedColor: const Color(0xFF818CF8),
        brightness: Brightness.dark,
      ),
      appBarTheme: const AppBarTheme(
        backgroundColor: Color(0xFF1E1E1E),
        foregroundColor: Colors.white,
        elevation: 0,
      ),
    );
  }
}

/// Derives harmonious header, body, border, and foreground colors
/// from any preset or custom note hex color.
class NotePalette {
  final Color body;
  final Color header;
  final Color border;
  final Color text;
  final Color mutedText;

  const NotePalette({
    required this.body,
    required this.header,
    required this.border,
    required this.text,
    required this.mutedText,
  });

  factory NotePalette.fromHex(String hex) {
    final base = AppConstants.colorFromHex(hex);
    final hsl = HSLColor.fromColor(base);
    final isDark = base.computeLuminance() < 0.4;

    final headerColor = isDark
        ? hsl.withLightness((hsl.lightness + 0.08).clamp(0.0, 1.0)).toColor()
        : hsl.withLightness((hsl.lightness - 0.07).clamp(0.0, 1.0)).toColor();

    final borderColor = isDark
        ? hsl.withLightness((hsl.lightness + 0.14).clamp(0.0, 1.0)).toColor()
        : hsl.withLightness((hsl.lightness - 0.14).clamp(0.0, 1.0)).toColor();

    return NotePalette(
      body: base,
      header: headerColor,
      border: borderColor,
      text: isDark ? const Color(0xFFF5F5F5) : const Color(0xFF1F1F1F),
      mutedText: isDark ? const Color(0xFFBDBDBD) : const Color(0xFF5F5F5F),
    );
  }
}
