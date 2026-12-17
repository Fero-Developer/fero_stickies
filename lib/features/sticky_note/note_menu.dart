import 'package:material_ui/material_ui.dart';
import '../../app/constants.dart';

/// Opens the `...` overflow menu inside a floating note:
/// - Row of 7 preset color swatches + custom color button
/// - "Notes list"
/// - "Delete note"
Future<void> showNoteOverflowMenu({
  required BuildContext anchorContext,
  required String currentColorHex,
  required ValueChanged<String> onColorSelected,
  required VoidCallback onOpenNotesList,
  required VoidCallback onDeleteNote,
}) async {
  final box = anchorContext.findRenderObject() as RenderBox?;
  final overlay =
      Overlay.of(anchorContext).context.findRenderObject() as RenderBox?;
  if (box == null || overlay == null) return;

  final topLeft = box.localToGlobal(Offset.zero, ancestor: overlay);
  final position = RelativeRect.fromLTRB(
    topLeft.dx - 180,
    topLeft.dy + box.size.height,
    overlay.size.width - topLeft.dx - box.size.width,
    0,
  );

  final selected = await showMenu<String>(
    context: anchorContext,
    position: position,
    elevation: 6,
    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(4)),
    items: [
      PopupMenuItem<String>(
        enabled: false,
        padding: EdgeInsets.zero,
        height: 44,
        child: _ColorSwatchRow(
          currentColorHex: currentColorHex,
          onSelect: (hex) {
            Navigator.of(anchorContext).pop('color:$hex');
          },
          onCustomColor: () {
            Navigator.of(anchorContext).pop('custom_color');
          },
        ),
      ),
      const PopupMenuDivider(height: 1),
      const PopupMenuItem<String>(
        value: 'list',
        child: Row(
          children: [
            Icon(Icons.notes, size: 18),
            SizedBox(width: 12),
            Text('Notes list'),
          ],
        ),
      ),
      const PopupMenuItem<String>(
        value: 'delete',
        child: Row(
          children: [
            Icon(Icons.delete_outline, size: 18, color: Color(0xFFD32F2F)),
            SizedBox(width: 12),
            Text('Delete note', style: TextStyle(color: Color(0xFFD32F2F))),
          ],
        ),
      ),
    ],
  );

  if (selected == null) return;

  if (selected.startsWith('color:')) {
    onColorSelected(selected.substring(6));
  } else if (selected == 'custom_color' && anchorContext.mounted) {
    final customHex = await _showCustomColorDialog(
      anchorContext,
      currentColorHex,
    );
    if (customHex != null) {
      onColorSelected(customHex);
    }
  } else if (selected == 'list') {
    onOpenNotesList();
  } else if (selected == 'delete') {
    onDeleteNote();
  }
}

class _ColorSwatchRow extends StatelessWidget {
  const _ColorSwatchRow({
    required this.currentColorHex,
    required this.onSelect,
    required this.onCustomColor,
  });

  final String currentColorHex;
  final ValueChanged<String> onSelect;
  final VoidCallback onCustomColor;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      height: 44,
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          for (final hex in AppConstants.presetColorHexes)
            _SwatchButton(
              color: AppConstants.colorFromHex(hex),
              isSelected: hex.toUpperCase() == currentColorHex.toUpperCase(),
              onTap: () => onSelect(hex),
            ),
          Tooltip(
            message: 'Custom color',
            child: InkWell(
              onTap: onCustomColor,
              child: const SizedBox(
                width: 34,
                height: 44,
                child: Icon(Icons.colorize, size: 16),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _SwatchButton extends StatelessWidget {
  const _SwatchButton({
    required this.color,
    required this.isSelected,
    required this.onTap,
  });

  final Color color;
  final bool isSelected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final isDark = color.computeLuminance() < 0.4;
    return InkWell(
      onTap: onTap,
      child: Container(
        width: 34,
        height: 44,
        color: color,
        alignment: Alignment.center,
        child: isSelected
            ? Icon(
                Icons.check,
                size: 16,
                color: isDark ? Colors.white : Colors.black87,
              )
            : null,
      ),
    );
  }
}

/// Lightweight custom hex color picker dialog (no extra package required).
Future<String?> _showCustomColorDialog(
  BuildContext context,
  String currentHex,
) async {
  final controller = TextEditingController(text: currentHex);
  final result = await showDialog<String>(
    context: context,
    builder: (ctx) {
      return StatefulBuilder(
        builder: (ctx, setState) {
          final preview = AppConstants.colorFromHex(controller.text);
          return AlertDialog(
            title: const Text('Custom note color'),
            content: Row(
              children: [
                Container(
                  width: 36,
                  height: 36,
                  decoration: BoxDecoration(
                    color: preview,
                    borderRadius: BorderRadius.circular(4),
                    border: Border.all(color: Colors.black26),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: TextField(
                    controller: controller,
                    decoration: const InputDecoration(
                      labelText: 'Hex color',
                      hintText: '#FFF7B1',
                      isDense: true,
                    ),
                    onChanged: (_) => setState(() {}),
                  ),
                ),
              ],
            ),
            actions: [
              TextButton(
                onPressed: () => Navigator.of(ctx).pop(),
                child: const Text('Cancel'),
              ),
              FilledButton(
                onPressed: () {
                  final cleaned = controller.text.trim().replaceAll('#', '');
                  if (RegExp(r'^[0-9a-fA-F]{6}$').hasMatch(cleaned)) {
                    Navigator.of(ctx).pop('#${cleaned.toUpperCase()}');
                  }
                },
                child: const Text('Apply'),
              ),
            ],
          );
        },
      );
    },
  );
  controller.dispose();
  return result;
}
