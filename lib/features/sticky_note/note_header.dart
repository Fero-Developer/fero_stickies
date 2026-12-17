import 'package:material_ui/material_ui.dart';
import 'package:window_manager/window_manager.dart';
import '../../app/theme.dart';

/// Draggable top header bar for a floating sticky note:
/// `[Pin (Always on top)] [+]   <drag area>   [...] [×]`
class NoteHeader extends StatelessWidget {
  const NoteHeader({
    super.key,
    required this.palette,
    required this.isAlwaysOnTop,
    required this.onTogglePin,
    required this.onNewNote,
    required this.onOpenMenu,
    required this.onClose,
  });

  final NotePalette palette;
  final bool isAlwaysOnTop;
  final VoidCallback onTogglePin;
  final VoidCallback onNewNote;
  final void Function(BuildContext buttonContext) onOpenMenu;
  final VoidCallback onClose;

  @override
  Widget build(BuildContext context) {
    return Container(
      height: 36,
      color: palette.header,
      child: Row(
        children: [
          // Pin (always on top) BEFORE +
          _HeaderAction(
            icon: isAlwaysOnTop ? Icons.push_pin : Icons.push_pin_outlined,
            tooltip: isAlwaysOnTop ? 'Unpin from top' : 'Always on top',
            color: isAlwaysOnTop ? palette.text : palette.mutedText,
            onPressed: onTogglePin,
          ),
          // New floating note
          _HeaderAction(
            icon: Icons.add,
            tooltip: 'New note',
            color: palette.text,
            onPressed: onNewNote,
          ),
          // Remaining header space drags the floating window
          const Expanded(
            child: DragToMoveArea(child: SizedBox.expand()),
          ),
          // Overflow menu (...)
          Builder(
            builder: (btnCtx) => _HeaderAction(
              icon: Icons.more_horiz,
              tooltip: 'Menu',
              color: palette.text,
              onPressed: () => onOpenMenu(btnCtx),
            ),
          ),
          // Close (hides window without deleting)
          _HeaderAction(
            icon: Icons.close,
            tooltip: 'Close note',
            color: palette.text,
            onPressed: onClose,
          ),
        ],
      ),
    );
  }
}

class _HeaderAction extends StatelessWidget {
  const _HeaderAction({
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
    return SizedBox(
      width: 34,
      height: 36,
      child: IconButton(
        padding: EdgeInsets.zero,
        iconSize: 18,
        splashRadius: 16,
        tooltip: tooltip,
        icon: Icon(icon, color: color),
        onPressed: onPressed,
      ),
    );
  }
}
