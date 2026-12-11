import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../files.dart';
import '../src/rust/api/vault.dart';
import '../state.dart';
import '../strings.dart';
import '../theme.dart';
import '../widgets.dart';

class KeysScreen extends StatefulWidget {
  const KeysScreen({super.key});

  @override
  State<KeysScreen> createState() => _KeysScreenState();
}

class _KeysScreenState extends State<KeysScreen> {
  /// The last generated pair. Kept only while the app runs.
  GeneratedKey? key;

  void generate() {
    final now = DateTime.now().toUtc().toIso8601String().split('.').first;
    setState(() => key = generateKey(postQuantum: AppState.postQuantum.value, created: '${now}Z'));
  }

  String get _stamp => DateTime.now().toIso8601String().substring(0, 10);

  Future<void> exportPrivate(GeneratedKey k) async {
    final s = S.current;
    final p = Palette.of(context);
    final ok = await showDialog<bool>(
      context: context,
      builder: (c) => AlertDialog(
        icon: Icon(Icons.warning_amber_rounded, color: p.warning, size: 36),
        title: Text(s.warnTitle),
        content: Text(s.warnBody),
        actions: [
          TextButton(onPressed: () => Navigator.pop(c, false), child: Text(s.cancel)),
          TextButton(onPressed: () => Navigator.pop(c, true), child: Text(s.warnOk)),
        ],
      ),
    );
    if (ok != true) return;
    if (await saveText('agevault-key-$_stamp.txt', k.identityFile) && mounted) toast(context, s.saved);
  }

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    final k = key;
    return Scaffold(
      appBar: AppBar(title: Text(s.tabKeys)),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(4, 0, 4, 16),
              child: Text(s.keysIntro, style: TextStyle(color: p.ink2)),
            ),
            Card(
              child: Column(
                children: [
                  ValueListenableBuilder(
                    valueListenable: AppState.postQuantum,
                    builder: (context, pq, _) => SwitchListTile(
                      value: pq,
                      onChanged: (v) => AppState.postQuantum.value = v,
                      title: Text(s.postQuantum),
                      subtitle: Text(s.pqHint, style: TextStyle(color: p.ink2, fontSize: 13)),
                    ),
                  ),
                  Padding(
                    padding: const EdgeInsets.all(12),
                    child: FilledButton.icon(
                      onPressed: generate,
                      icon: const Icon(Icons.vpn_key_outlined),
                      label: Text(s.generate),
                    ),
                  ),
                ],
              ),
            ),
            if (k != null) ...[
              const SizedBox(height: 20),
              Section(
                title: s.publicKey,
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      SelectableText(
                        k.publicKey,
                        maxLines: 4,
                        style: TextStyle(fontFamily: 'monospace', fontSize: 12, color: p.ink),
                      ),
                      const SizedBox(height: 8),
                      Wrap(
                        spacing: 4,
                        children: [
                          TextButton.icon(
                            onPressed: () async {
                              await Clipboard.setData(ClipboardData(text: k.publicKey));
                              if (context.mounted) toast(context, s.copied);
                            },
                            icon: const Icon(Icons.copy, size: 18),
                            label: Text(s.copy),
                          ),
                          TextButton.icon(
                            onPressed: () => shareText(k.publicKey, subject: 'age public key'),
                            icon: const Icon(Icons.ios_share, size: 18),
                            label: Text(s.exportPublic),
                          ),
                          TextButton.icon(
                            onPressed: () {
                              final cur = AppState.recipients.text.trim();
                              if (!cur.split('\n').map((l) => l.trim()).contains(k.publicKey)) {
                                AppState.recipients.text = cur.isEmpty ? k.publicKey : '$cur\n${k.publicKey}';
                              }
                              AppState.encryptByKey.value = true;
                              AppState.tab.value = 0;
                            },
                            icon: const Icon(Icons.lock_outline, size: 18),
                            label: Text(s.useForEncrypt),
                          ),
                        ],
                      ),
                    ],
                  ),
                ),
              ),
              Section(
                title: s.secretKey,
                child: Padding(
                  padding: const EdgeInsets.all(12),
                  child: Wrap(
                    spacing: 4,
                    children: [
                      TextButton.icon(
                        onPressed: () => exportPrivate(k),
                        icon: Icon(Icons.save_alt, size: 18, color: p.warning),
                        label: Text(s.exportPrivate, style: TextStyle(color: p.warning)),
                      ),
                      TextButton.icon(
                        onPressed: () {
                          AppState.identity.text = k.identityFile;
                          AppState.decryptByKey.value = true;
                          AppState.tab.value = 1;
                        },
                        icon: const Icon(Icons.lock_open_outlined, size: 18),
                        label: Text(s.useForDecrypt),
                      ),
                    ],
                  ),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
