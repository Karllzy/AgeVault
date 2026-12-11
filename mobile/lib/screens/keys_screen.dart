import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../files.dart';
import '../keyring.dart';
import '../state.dart';
import '../strings.dart';
import '../theme.dart';
import '../ui.dart';

/// The Keys tab: the current key pair, with Share / Copy / Export for the public key and
/// a backup of the private key, and the earlier key pairs under Recent keys.
/// Every pair is saved on the phone by [Keyring].
class KeysScreen extends StatelessWidget {
  const KeysScreen({super.key});

  static Future<void> generate(BuildContext context) async {
    await Keyring.generate(postQuantum: AppState.postQuantum.value);
    if (Keyring.saveError.value != null && context.mounted) toast(context, S.current.keySaveFailed);
  }

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return SafeArea(
      bottom: false,
      child: ValueListenableBuilder(
        valueListenable: Keyring.keys,
        builder: (context, keys, _) => ListView(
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
                        Text(s.pqHint, style: TextStyle(fontSize: 12, color: p.ink2)),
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
            if (Keyring.loadError != null) ...[
              const SizedBox(height: 14),
              Hint(s.keysLoadFailed, color: p.warning),
            ],
            const SizedBox(height: 18),
            if (keys.isEmpty) ...[
              Hint(s.noKeyBody),
              const SizedBox(height: 16),
              Pill(label: s.createKey, icon: Icons.key_rounded, onPressed: () => generate(context)),
            ] else ...[
              SectionLabel(
                s.currentKey,
                trailing: TextLink(
                  label: s.newKey,
                  icon: Icons.add_rounded,
                  size: 14,
                  weight: FontWeight.w600,
                  onPressed: () => generate(context),
                ),
              ),
              const SizedBox(height: 4),
              _CurrentKey(keys.first),
              if (keys.length > 1) ...[
                const SizedBox(height: 18),
                SectionLabel(s.recentKeys),
                const SizedBox(height: 8),
                Rows(indent: 64, children: [for (final k in keys.skip(1)) _RecentKey(k)]),
              ],
              const SizedBox(height: 8),
              Hint(s.keysSavedHint),
              const SizedBox(height: 16),
              Center(
                child: TextLink(
                  label: s.deleteKey,
                  color: p.danger,
                  onPressed: () => _delete(context, keys.first),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// The key in use: its public key with Share / Copy / Export, and its private key.
class _CurrentKey extends StatelessWidget {
  const _CurrentKey(this.k);
  final SavedKey k;

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return Group(
      padding: const EdgeInsets.fromLTRB(16, 14, 16, 14),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Wrap(
            spacing: 8,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Tag(s.inUse, color: p.success),
              if (!k.backedUp) Tag(s.notBackedUp, color: p.warning),
              Text(_made(k), style: TextStyle(fontSize: 12, color: p.ink2)),
            ],
          ),
          const SizedBox(height: 12),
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
                  onPressed: () =>
                      _sendPublic(context, k, () => shareText(k.publicKey, subject: 'age public key')),
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Pill(
                  label: s.copy,
                  height: 40,
                  style: PillStyle.secondary,
                  onPressed: () => _sendPublic(context, k, () async {
                    await Clipboard.setData(ClipboardData(text: k.publicKey));
                    if (context.mounted) toast(context, s.copied);
                  }),
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Pill(
                  label: s.export,
                  height: 40,
                  style: PillStyle.secondary,
                  onPressed: () => _sendPublic(context, k, () async {
                    final name = 'agevault-public-${_stamp(k)}.txt';
                    if (await saveText(name, '${k.publicKey}\n') && context.mounted) toast(context, s.saved);
                  }),
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Container(height: 1, color: p.hairline),
          const SizedBox(height: 12),
          Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(s.privateKey, style: TextStyle(fontSize: 12, color: p.ink2)),
                    const SizedBox(height: 2),
                    Text(
                      '${k.postQuantum ? 'AGE-SECRET-KEY-PQ-1' : 'AGE-SECRET-KEY-1'}••••••',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 13, fontFamily: mono, color: p.ink2),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 12),
              SizedBox(
                width: 104,
                child: Pill(
                  label: k.backedUp ? s.export : s.backUp,
                  height: 40,
                  style: k.backedUp ? PillStyle.secondary : PillStyle.warning,
                  onPressed: () => backUpPrivateKey(context, k),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

/// An earlier key pair. Tap to use it again; swipe to delete it.
class _RecentKey extends StatelessWidget {
  const _RecentKey(this.k);
  final SavedKey k;

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return Dismissible(
      key: ValueKey(k.publicKey),
      direction: DismissDirection.endToStart,
      confirmDismiss: (_) => _confirmDelete(context, k),
      onDismissed: (_) => Keyring.delete(k),
      background: Container(
        color: p.danger,
        alignment: Alignment.centerRight,
        padding: const EdgeInsets.only(right: 24),
        child: Icon(Icons.delete_outline_rounded, color: p.onAlert),
      ),
      child: ItemRow(
        icon: Icons.key_rounded,
        title: shortKey(k.publicKey),
        mono: true,
        subtitle: '${_made(k)} · ${k.backedUp ? s.backedUp : s.notBackedUp}',
        subtitleColor: k.backedUp ? p.ink2 : p.warning,
        onTap: () => Keyring.use(k),
        trailing: TextLink(label: s.useKey, weight: FontWeight.w600, onPressed: () => Keyring.use(k)),
      ),
    );
  }
}

/// `Post-quantum key · 09:41`, or the date for a key from another day.
String _made(SavedKey k) {
  final s = S.current;
  final t = k.created.toLocal();
  final now = DateTime.now();
  final today = t.year == now.year && t.month == now.month && t.day == now.day;
  final date = '${t.year}-${t.month.toString().padLeft(2, '0')}-${t.day.toString().padLeft(2, '0')}';
  return '${k.postQuantum ? s.kindPq : s.kindX25519} · ${today ? clock(t) : date}';
}

/// The date and the end of the public key, to tell exported files apart.
String _stamp(SavedKey k) =>
    '${k.created.toLocal().toIso8601String().substring(0, 10)}-${k.publicKey.substring(k.publicKey.length - 6)}';

/// Before the public key goes out the first time, offers to back up the private key:
/// files encrypted to it can only be opened with it.
Future<void> _sendPublic(BuildContext context, SavedKey k, Future<void> Function() send) async {
  if (!k.backedUp && !k.shareWarned) {
    final s = S.current;
    final p = Palette.of(context);
    final backUp = await askSheet(
      context,
      icon: Icons.warning_amber_rounded,
      color: p.warning,
      title: s.shareFirstTitle,
      body: s.shareFirstBody,
      ok: s.backUpNow,
      no: s.continueAnyway,
    );
    if (backUp == null) return;
    await Keyring.markShareWarned(k);
    if (backUp && !(context.mounted && await backUpPrivateKey(context, k))) return;
  }
  try {
    await send();
  } catch (e) {
    if (context.mounted) toast(context, plainError(e));
  }
}

/// Exports the private key after the warning, and marks it backed up.
Future<bool> backUpPrivateKey(BuildContext context, SavedKey k) async {
  final s = S.current;
  final p = Palette.of(context);
  final ok = await askSheet(
    context,
    icon: Icons.warning_amber_rounded,
    color: p.warning,
    title: s.warnTitle,
    body: s.warnBody,
    ok: s.warnOk,
    no: s.cancel,
  );
  if (ok != true) return false;
  try {
    if (!await saveText('agevault-key-${_stamp(k)}.txt', k.identity)) return false;
  } catch (e) {
    if (context.mounted) toast(context, plainError(e));
    return false;
  }
  await Keyring.markBackedUp(k);
  if (context.mounted) toast(context, s.saved);
  return true;
}

Future<bool> _confirmDelete(BuildContext context, SavedKey k) async =>
    await askSheet(
      context,
      icon: Icons.delete_outline_rounded,
      color: Palette.of(context).danger,
      title: S.current.deleteTitle,
      body: S.current.deleteBody,
      ok: S.current.delete,
      no: S.current.cancel,
      okStyle: PillStyle.danger,
    ) ==
    true;

Future<void> _delete(BuildContext context, SavedKey k) async {
  if (await _confirmDelete(context, k)) await Keyring.delete(k);
}
