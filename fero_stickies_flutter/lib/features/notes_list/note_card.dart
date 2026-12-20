import 'package:material_ui/material_ui.dart';
import '../../app/theme.dart';
import '../../data/note_model.dart';

/// Preview card shown in the Notes List window.
/// Displays a folded bottom-right corner when [note.isOpen] is true.
class NoteCard extends StatelessWidget {
  const NoteCard({
    super.key,
    required this.note,
    required this.onTap,
    required this.onDelete,
  });

  final NoteModel note;
  final VoidCallback onTap;
  final VoidCallback onDelete;

  String _formatTimestamp(int epochMs) {
    final dt = DateTime.fromMillisecondsSinceEpoch(epochMs);
    final now = DateTime.now();
    final isToday =
        dt.year == now.year && dt.month == now.month && dt.day == now.day;

    if (isToday) {
      final hour12 = dt.hour % 12 == 0 ? 12 : dt.hour % 12;
      final minute = dt.minute.toString().padLeft(2, '0');
      final period = dt.hour >= 12 ? 'PM' : 'AM';
      return '$hour12:$minute $period';
    }
    return '${dt.month}/${dt.day}/${dt.year}';
  }

  @override
  Widget build(BuildContext context) {
    final palette = NotePalette.fromHex(note.colorHex);
    final preview = note.plainText.trim();
    final isEmpty = preview.isEmpty;

    return Padding(
      padding: const EdgeInsets.only(bottom: 10),
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          onTap: onTap,
          onSecondaryTapUp: (details) => _showContextMenu(context, details),
          borderRadius: BorderRadius.circular(3),
          child: CustomPaint(
            foregroundPainter: note.isOpen
                ? _DogEarPainter(
                    foldColor: palette.border,
                    cutoutColor: Theme.of(context).scaffoldBackgroundColor,
                  )
                : null,
            child: Container(
              width: double.infinity,
              constraints: const BoxConstraints(minHeight: 74),
              decoration: BoxDecoration(
                color: palette.body,
                borderRadius: BorderRadius.circular(3),
                border: Border(
                  top: BorderSide(color: palette.header, width: 3),
                ),
              ),
              padding: const EdgeInsets.fromLTRB(14, 10, 14, 14),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Align(
                    alignment: Alignment.topRight,
                    child: Text(
                      _formatTimestamp(note.updatedAt),
                      style: TextStyle(
                        fontSize: 11,
                        color: palette.mutedText,
                      ),
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    isEmpty ? 'Take a note...' : preview,
                    maxLines: 4,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: 13.5,
                      height: 1.35,
                      fontWeight: isEmpty ? FontWeight.w400 : FontWeight.w500,
                      color: isEmpty ? palette.mutedText : palette.text,
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  Future<void> _showContextMenu(
    BuildContext context,
    TapUpDetails details,
  ) async {
    final pos = details.globalPosition;
    final selected = await showMenu<String>(
      context: context,
      position: RelativeRect.fromLTRB(pos.dx, pos.dy, pos.dx, pos.dy),
      items: const [
        PopupMenuItem(
          value: 'open',
          child: ListTile(
            dense: true,
            contentPadding: EdgeInsets.zero,
            leading: Icon(Icons.open_in_new, size: 18),
            title: Text('Open note'),
          ),
        ),
        PopupMenuItem(
          value: 'delete',
          child: ListTile(
            dense: true,
            contentPadding: EdgeInsets.zero,
            leading: Icon(Icons.delete_outline, size: 18, color: Colors.red),
            title: Text('Delete note', style: TextStyle(color: Colors.red)),
          ),
        ),
      ],
    );

    if (selected == 'open') {
      onTap();
    } else if (selected == 'delete') {
      onDelete();
    }
  }
}

/// Paints the small folded corner in the bottom-right to show the note is open.
class _DogEarPainter extends CustomPainter {
  _DogEarPainter({
    required this.foldColor,
    required this.cutoutColor,
  });

  final Color foldColor;
  final Color cutoutColor;

  @override
  void paint(Canvas canvas, Size size) {
    const foldSize = 13.0;

    // Mask the outer bottom-right triangle.
    final cutout = Path()
      ..moveTo(size.width - foldSize, size.height)
      ..lineTo(size.width, size.height)
      ..lineTo(size.width, size.height - foldSize)
      ..close();
    canvas.drawPath(cutout, Paint()..color = cutoutColor);

    // Draw the folded flap.
    final flap = Path()
      ..moveTo(size.width - foldSize, size.height)
      ..lineTo(size.width - foldSize, size.height - foldSize)
      ..lineTo(size.width, size.height - foldSize)
      ..close();
    canvas.drawPath(flap, Paint()..color = foldColor);
  }

  @override
  bool shouldRepaint(covariant _DogEarPainter oldDelegate) {
    return oldDelegate.foldColor != foldColor ||
        oldDelegate.cutoutColor != cutoutColor;
  }
}
