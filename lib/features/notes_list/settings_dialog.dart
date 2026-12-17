import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../data/providers.dart';

/// Settings dialog for switching between Light, Dark, and System modes.
class SettingsDialog extends ConsumerWidget {
  const SettingsDialog({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final currentMode = ref.watch(themeModeProvider);
    final notifier = ref.read(themeModeProvider.notifier);

    return AlertDialog(
      title: const Text('Settings'),
      content: RadioGroup<ThemeMode>(
        groupValue: currentMode,
        onChanged: (mode) {
          if (mode != null) notifier.setThemeMode(mode);
        },
        child: const Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Color mode',
              style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600),
            ),
            SizedBox(height: 8),
            RadioListTile<ThemeMode>(
              value: ThemeMode.light,
              contentPadding: EdgeInsets.zero,
              title: Text('Light'),
            ),
            RadioListTile<ThemeMode>(
              value: ThemeMode.dark,
              contentPadding: EdgeInsets.zero,
              title: Text('Dark'),
            ),
            RadioListTile<ThemeMode>(
              value: ThemeMode.system,
              contentPadding: EdgeInsets.zero,
              title: Text('Use system setting'),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Close'),
        ),
      ],
    );
  }
}
