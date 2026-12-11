import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../files.dart';
import '../src/rust/api/vault.dart';
import '../state.dart';
import '../strings.dart';
import '../theme.dart';
import '../ui.dart';

/// The Keys tab: make a key pair, share the public key, export the private key.
/// The pair lives only while the app runs; nothing about it is saved.
class KeysScreen extends StatelessWidget {
  const KeysScreen({super.key});

  static void generate() {
    final now = DateTime.now().toUtc().toIso8601String().split('.').first;
    AppState.myKey.value = generateKey(postQuantum: AppState.postQuantum.value, created: '${now}Z');
  }

  static String get _stamp => DateTime.now().toIso8601String().substring(0, 10);

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return SafeArea(
      bottom: false,
      child: ValueListenableBuilder(
        valueListenable: AppState.myKey,
        builder: (context, k, _) => ListView(
          padding: const EdgeInsets.fromLTRB(20, 16, 20, 24),
          children: [
            LargeTitle(s.tabKeys),
            const SizedBox(height: 8),
            Text(s.keysIntro, style: TextStyle(fontSize: 14, height: 1.43, color: p.ink2)),
            const SizedBox(height: 18),
            Group(
              padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
              child: Row(
                children: [
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(s.postQuantum, style: TextStyle(fontSize: 16, color: p.ink)),
                        const SizedBox(height: 2),
                        Text(s.pqHint, style: TextStyle(fontSize: 12, color: p.ink3)),
                      ],
                    ),
                  ),
                  ValueListenableBuilder(
                    valueListenable: AppState.postQuantum,
                    builder: (context, pq, _) => IosSwitch(
                      value: pq,
                      label: s.postQuantum,
                      onChanged: (v) => AppState.postQuantum.value = v,
                    ),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 18),
            if (k == null) ...[
              Hint(s.noKeyBody),
              const SizedBox(height: 16),
              Pill(label: s.createKey, icon: Icons.key_rounded, onPressed: generate),
            ] else ...[
              SectionLabel(s.publicKey),
              const SizedBox(height: 8),
              Group(
                padding: const EdgeInsets.fromLTRB(16, 14, 16, 14),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    // A post-quantum key is about 2,000 characters: show the start, and
                    // let Share, Copy and Export give the whole key.
                    Text(
                      k.publicKey,
                      maxLines: 4,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 13, height: 1.45, fontFamily: mono, color: p.ink),
                    ),
                    const SizedBox(height: 12),
                    Row(
                      children: [
                        Expanded(
                          child: Pill(
                            label: s.share,
                            height: 40,
                            onPressed: () => shareText(k.publicKey, subject: 'age public key'),
                          ),
                        ),
                        const SizedBox(width: 8),
                        Expanded(
                          child: Pill(
                            label: s.copy,
                            height: 40,
                            style: PillStyle.secondary,
                            onPressed: () async {
                              await Clipboard.setData(ClipboardData(text: k.publicKey));
                              if (context.mounted) toast(context, s.copied);
                            },
                          ),
                        ),
                        const SizedBox(width: 8),
                        Expanded(
                          child: Pill(
                            label: s.export,
                            height: 40,
                            style: PillStyle.secondary,
                            onPressed: () async {
                              if (await saveText('agevault-public-$_stamp.txt', '${k.publicKey}\n') &&
                                  context.mounted) {
                                toast(context, s.saved);
                              }
                            },
                          ),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
              const SizedBox(height: 18),
              SectionLabel(s.secretKey),
              const SizedBox(height: 8),
              Group(
                padding: const EdgeInsets.fromLTRB(16, 12, 12, 12),
                child: Row(
                  children: [
                    Expanded(
                      child: Text(
                        '${k.publicKey.startsWith('age1pq') ? 'AGE-SECRET-KEY-PQ-1' : 'AGE-SECRET-KEY-1'}••••••••••',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(fontSize: 13, fontFamily: mono, color: p.ink2),
                      ),
                    ),
                    const SizedBox(width: 12),
                    SizedBox(
                      width: 96,
                      child: Pill(
                        label: s.export,
                        height: 40,
                        style: PillStyle.secondary,
                        onPressed: () => _exportPrivate(context, k),
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(height: 24),
              Center(
                child: TextLink(label: s.newKey, onPressed: generate),
              ),
            ],
          ],
        ),
      ),
    );
  }

  Future<void> _exportPrivate(BuildContext context, GeneratedKey k) async {
    final s = S.current;
    final p = Palette.of(context);
    final ok = await showModalBottomSheet<bool>(
      context: context,
      backgroundColor: p.group,
      showDragHandle: true,
      shape: const RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(28))),
      builder: (c) => SafeArea(
        child: Padding(
          padding: const EdgeInsets.fromLTRB(24, 0, 24, 16),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              RoundBadge(icon: Icons.warning_amber_rounded, color: p.warning, size: 68),
              const SizedBox(height: 14),
              Text(
                s.warnTitle,
                textAlign: TextAlign.center,
                style: TextStyle(fontSize: 20, fontWeight: FontWeight.w700, color: p.ink),
              ),
              const SizedBox(height: 10),
              Text(
                s.warnBody,
                textAlign: TextAlign.center,
                style: TextStyle(fontSize: 15, height: 1.47, color: p.ink2),
              ),
              const SizedBox(height: 22),
              Pill(label: s.warnOk, onPressed: () => Navigator.pop(c, true)),
              const SizedBox(height: 10),
              Pill(label: s.cancel, style: PillStyle.secondary, onPressed: () => Navigator.pop(c, false)),
            ],
          ),
        ),
      ),
    );
    if (ok != true) return;
    if (await saveText('agevault-key-$_stamp.txt', k.identityFile) && context.mounted) {
      toast(context, s.saved);
    }
  }
}
