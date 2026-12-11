import 'package:material_ui/material_ui.dart';

import '../state.dart';
import '../strings.dart';
import '../theme.dart';
import '../ui.dart';

/// The Settings tab: appearance and language, and what AgeVault does with your data.
class SettingsScreen extends StatelessWidget {
  const SettingsScreen({super.key});

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return SafeArea(
      bottom: false,
      child: ListView(
        padding: const EdgeInsets.fromLTRB(20, 16, 20, 24),
        children: [
          LargeTitle(s.tabSettings),
          const SizedBox(height: 18),
          SectionLabel(s.appearance),
          const SizedBox(height: 8),
          ValueListenableBuilder(
            valueListenable: AppState.themeMode,
            builder: (context, mode, _) => Segmented<ThemeMode>(
              label: s.appearance,
              segments: [
                Segment(ThemeMode.system, s.themeSystem, Icons.brightness_auto_outlined),
                Segment(ThemeMode.light, s.themeLight, Icons.light_mode_outlined),
                Segment(ThemeMode.dark, s.themeDark, Icons.dark_mode_outlined),
              ],
              value: mode,
              onChanged: (m) => AppState.themeMode.value = m,
            ),
          ),
          const SizedBox(height: 22),
          SectionLabel(s.language),
          const SizedBox(height: 8),
          ValueListenableBuilder(
            valueListenable: AppState.language,
            builder: (context, lang, _) => Rows(
              indent: 16,
              children: [
                for (final (tag, name) in [
                  ('system', s.followSystem),
                  for (final e in S.languages.entries) (e.key, e.value.languageName),
                ])
                  InkWell(
                    onTap: () => AppState.language.value = tag,
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(minHeight: 52),
                      child: Padding(
                        padding: const EdgeInsets.symmetric(horizontal: 16),
                        child: Row(
                          children: [
                            Expanded(
                              child: Text(name, style: TextStyle(fontSize: 16, color: p.ink)),
                            ),
                            if (lang == tag) Icon(Icons.check_rounded, size: 22, color: p.link),
                          ],
                        ),
                      ),
                    ),
                  ),
              ],
            ),
          ),
          const SizedBox(height: 22),
          SectionLabel(s.about),
          const SizedBox(height: 8),
          Group(
            padding: const EdgeInsets.all(16),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                const AppMark(size: 40),
                const SizedBox(width: 14),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        s.appName,
                        style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600, color: p.ink),
                      ),
                      const SizedBox(height: 4),
                      Text(s.aboutBody, style: TextStyle(fontSize: 14, height: 1.43, color: p.ink2)),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
