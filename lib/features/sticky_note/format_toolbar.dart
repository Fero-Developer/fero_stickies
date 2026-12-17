import 'package:material_ui/material_ui.dart';
import 'package:flutter_quill/flutter_quill.dart';
import '../../app/theme.dart';

/// Bottom formatting toolbar for a focused sticky note:
/// `[B] [I] [U] [ab] [Bullet list] [Import image]`
class FormatToolbar extends StatelessWidget {
  const FormatToolbar({
    super.key,
    required this.controller,
    required this.palette,
    required this.onImportImage,
  });

  final QuillController controller;
  final NotePalette palette;
  final VoidCallback onImportImage;

  bool _isAttributeActive(Attribute attr) {
    final style = controller.getSelectionStyle();
    return style.attributes.containsKey(attr.key) &&
        style.attributes[attr.key]?.value == attr.value;
  }

  void _toggleInline(Attribute attr) {
    final isActive = _isAttributeActive(attr);
    controller.formatSelection(isActive ? Attribute.clone(attr, null) : attr);
  }

  @override
  Widget build(BuildContext context) {
    return Container(
      height: 38,
      decoration: BoxDecoration(
        color: palette.body,
        border: Border(top: BorderSide(color: palette.border, width: 0.7)),
      ),
      child: ListenableBuilder(
        listenable: controller,
        builder: (context, _) {
          return Row(
            children: [
              _ToolbarButton(
                label: 'B',
                tooltip: 'Bold (Ctrl+B)',
                isActive: _isAttributeActive(Attribute.bold),
                palette: palette,
                textStyle: const TextStyle(fontWeight: FontWeight.w800),
                onPressed: () => _toggleInline(Attribute.bold),
              ),
              _ToolbarButton(
                label: 'I',
                tooltip: 'Italic (Ctrl+I)',
                isActive: _isAttributeActive(Attribute.italic),
                palette: palette,
                textStyle: const TextStyle(fontStyle: FontStyle.italic),
                onPressed: () => _toggleInline(Attribute.italic),
              ),
              _ToolbarButton(
                label: 'U',
                tooltip: 'Underline (Ctrl+U)',
                isActive: _isAttributeActive(Attribute.underline),
                palette: palette,
                textStyle: const TextStyle(
                  decoration: TextDecoration.underline,
                ),
                onPressed: () => _toggleInline(Attribute.underline),
              ),
              _ToolbarButton(
                label: 'ab',
                tooltip: 'Strikethrough',
                isActive: _isAttributeActive(Attribute.strikeThrough),
                palette: palette,
                textStyle: const TextStyle(
                  decoration: TextDecoration.lineThrough,
                ),
                onPressed: () => _toggleInline(Attribute.strikeThrough),
              ),
              _ToolbarIconButton(
                icon: Icons.format_list_bulleted,
                tooltip: 'Toggle list',
                isActive: _isAttributeActive(Attribute.ul),
                palette: palette,
                onPressed: () => _toggleInline(Attribute.ul),
              ),
              _ToolbarIconButton(
                icon: Icons.image_outlined,
                tooltip: 'Add image',
                isActive: false,
                palette: palette,
                onPressed: onImportImage,
              ),
            ],
          );
        },
      ),
    );
  }
}

class _ToolbarButton extends StatelessWidget {
  const _ToolbarButton({
    required this.label,
    required this.tooltip,
    required this.isActive,
    required this.palette,
    required this.textStyle,
    required this.onPressed,
  });

  final String label;
  final String tooltip;
  final bool isActive;
  final NotePalette palette;
  final TextStyle textStyle;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return Tooltip(
      message: tooltip,
      child: InkWell(
        onTap: onPressed,
        child: Container(
          width: 38,
          height: 38,
          color: isActive ? palette.header : Colors.transparent,
          alignment: Alignment.center,
          child: Text(
            label,
            style: textStyle.copyWith(
              fontSize: 15,
              color: palette.text,
            ),
          ),
        ),
      ),
    );
  }
}

class _ToolbarIconButton extends StatelessWidget {
  const _ToolbarIconButton({
    required this.icon,
    required this.tooltip,
    required this.isActive,
    required this.palette,
    required this.onPressed,
  });

  final IconData icon;
  final String tooltip;
  final bool isActive;
  final NotePalette palette;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return Tooltip(
      message: tooltip,
      child: InkWell(
        onTap: onPressed,
        child: Container(
          width: 38,
          height: 38,
          color: isActive ? palette.header : Colors.transparent,
          alignment: Alignment.center,
          child: Icon(icon, size: 18, color: palette.text),
        ),
      ),
    );
  }
}
