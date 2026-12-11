import 'package:material_ui/material_ui.dart';

import '../files.dart';
import '../run_page.dart';
import '../state.dart';
import '../strings.dart';
import '../theme.dart';
import '../ui.dart';
import 'decrypt_page.dart';
import 'encrypt_page.dart';

/// Opens the page for [items]: Decrypt when every one is a `.age` file, else Encrypt.
Future<void> openItems(BuildContext context, List<Picked> items, {bool? decrypt}) {
  final dec =
      decrypt ?? (items.isNotEmpty && items.every((i) => !i.isDir && i.name.toLowerCase().endsWith('.age')));
  return Navigator.push(
    context,
    MaterialPageRoute(
      builder: (_) => dec ? DecryptPage(items: items) : EncryptPage(items: items),
    ),
  );
}

/// The first tab: choose files or a folder, and what was done recently.
class VaultScreen extends StatefulWidget {
  const VaultScreen({super.key});

  @override
  State<VaultScreen> createState() => _VaultScreenState();
}

class _VaultScreenState extends State<VaultScreen> {
  /// Which button is busy copying what the user chose.
  String? busy;

  Future<void> choose(String which) async {
    setState(() => busy = which);
    try {
      final items = which == 'files' ? await pickFiles() : [?await pickFolder()];
      if (items.isNotEmpty && mounted) {
        setState(() => busy = null);
        await openItems(context, items);
      }
    } catch (e) {
      if (mounted) toast(context, plainError(e));
    } finally {
      if (mounted) setState(() => busy = null);
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return SafeArea(
      bottom: false,
      child: ListView(
        padding: const EdgeInsets.fromLTRB(20, 16, 20, 24),
        children: [
          LargeTitle(
            s.appName,
            leading: const AppMark(),
            trailing: RoundIconButton(
              icon: Icons.language_rounded,
              tooltip: s.languageAndTheme,
              onPressed: () => AppState.tab.value = 2,
            ),
          ),
          const SizedBox(height: 18),
          Group(
            radius: 22,
            padding: const EdgeInsets.fromLTRB(20, 22, 20, 14),
            child: Column(
              children: [
                Container(
                  width: 96,
                  height: 96,
                  decoration: BoxDecoration(color: p.accent.withValues(alpha: 0.08), shape: BoxShape.circle),
                  alignment: Alignment.center,
                  child: Container(
                    width: 68,
                    height: 68,
                    decoration: BoxDecoration(
                      color: p.accent.withValues(alpha: 0.14),
                      shape: BoxShape.circle,
                    ),
                    child: Icon(Icons.lock_outline_rounded, size: 34, color: p.accent),
                  ),
                ),
                const SizedBox(height: 14),
                Text(
                  s.heroTitle,
                  style: TextStyle(fontSize: 20, fontWeight: FontWeight.w700, color: p.ink),
                ),
                const SizedBox(height: 4),
                Text(
                  s.heroBody,
                  textAlign: TextAlign.center,
                  style: TextStyle(fontSize: 14, height: 1.43, color: p.ink2),
                ),
                const SizedBox(height: 18),
                Row(
                  children: [
                    Expanded(
                      child: Pill(
                        label: s.chooseFiles,
                        icon: Icons.description_outlined,
                        height: 48,
                        busy: busy == 'files',
                        onPressed: busy == null ? () => choose('files') : null,
                      ),
                    ),
                    const SizedBox(width: 10),
                    Expanded(
                      child: Pill(
                        label: s.chooseFolder,
                        icon: Icons.folder_outlined,
                        height: 48,
                        style: PillStyle.secondary,
                        busy: busy == 'folder',
                        onPressed: busy == null ? () => choose('folder') : null,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                Row(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Icon(Icons.ios_share_rounded, size: 15, color: p.ink3),
                    const SizedBox(width: 6),
                    Flexible(
                      child: Text(s.shareHint, style: TextStyle(fontSize: 13, color: p.ink3)),
                    ),
                  ],
                ),
              ],
            ),
          ),
          ValueListenableBuilder(
            valueListenable: AppState.recent,
            builder: (context, recent, _) => recent.isEmpty
                ? const SizedBox()
                : Padding(
                    padding: const EdgeInsets.only(top: 18),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        SectionLabel(
                          s.recent,
                          upper: true,
                          trailing: TextLink(
                            label: s.clear,
                            size: 14,
                            onPressed: () => AppState.recent.value = const [],
                          ),
                        ),
                        Rows(
                          children: [
                            for (final b in recent)
                              ItemRow(
                                icon: b.ok == 0
                                    ? Icons.error_outline_rounded
                                    : b.encrypt
                                    ? Icons.lock_outline_rounded
                                    : Icons.lock_open_rounded,
                                tint: b.ok == 0
                                    ? p.danger
                                    : b.encrypt
                                    ? p.accent
                                    : p.success,
                                title: _title(b),
                                subtitle: _meta(b),
                                onTap: () => Navigator.push(
                                  context,
                                  MaterialPageRoute(builder: (_) => RunPage.view(b)),
                                ),
                              ),
                          ],
                        ),
                      ],
                    ),
                  ),
          ),
        ],
      ),
    );
  }

  String _title(Batch b) {
    final (first, more) = namesTitle(b.names);
    return more == null ? first : '$first $more';
  }

  String _meta(Batch b) {
    final s = S.current;
    final what = b.ok == 0
        ? s.failedMeta
        : !b.encrypt
        ? s.decryptedMeta
        : b.recipients == 1
        ? s.encryptedToOne
        : b.recipients > 1
        ? s.encryptedToMany.replaceAll('{n}', '${b.recipients}')
        : s.encryptedMeta;
    return [what, ?b.packedAs, clock(b.at)].join(' · ');
  }
}
