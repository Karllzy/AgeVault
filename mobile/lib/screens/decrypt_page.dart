import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../files.dart';
import '../keyring.dart';
import '../run_page.dart';
import '../src/rust/api/vault.dart';
import '../state.dart';
import '../strings.dart';
import '../theme.dart';
import '../ui.dart';
import 'common.dart';

/// Decrypts the chosen `.age` files with a passphrase or a private key.
class DecryptPage extends StatefulWidget {
  const DecryptPage({super.key, required this.items});
  final List<Picked> items;

  @override
  State<DecryptPage> createState() => _DecryptPageState();
}

class _DecryptPageState extends State<DecryptPage> {
  late final items = [...widget.items];
  bool adding = false;
  final pass = TextEditingController();
  bool visible = false;

  @override
  void initState() {
    super.initState();
    AppState.toDecrypt.addListener(_takeShared);
  }

  @override
  void dispose() {
    AppState.toDecrypt.removeListener(_takeShared);
    for (final i in items) {
      i.delete();
    }
    super.dispose();
  }

  /// Takes `.age` files other apps share while this page is open.
  void _takeShared() {
    final shared = AppState.toDecrypt.value;
    if (shared.isEmpty) return;
    AppState.toDecrypt.value = const [];
    setState(() => items.addAll(shared));
  }

  Future<void> add() async {
    setState(() => adding = true);
    try {
      final picked = await pickFiles();
      if (mounted) setState(() => items.addAll(picked));
    } catch (e) {
      if (mounted) toast(context, plainError(e));
    } finally {
      if (mounted) setState(() => adding = false);
    }
  }

  void remove(Picked p) {
    setState(() => items.remove(p));
    p.delete();
    if (items.isEmpty) Navigator.pop(context);
  }

  void useIdentity(String text) {
    try {
      checkIdentity(text: text);
      AppState.identity.value = text.trim();
    } catch (e) {
      toast(context, plainError(e));
    }
  }

  Future<void> run() async {
    final s = S.current;
    FocusScope.of(context).unfocus();
    final DecryptWith with_;
    if (AppState.decryptByKey.value) {
      final id = AppState.identity.value;
      if (id == null) return toast(context, s.errNoIdentity);
      with_ = DecryptWith.identity(id);
    } else {
      if (pass.text.isEmpty) return toast(context, s.errPassEmpty);
      with_ = DecryptWith.passphrase(pass.text);
    }

    final inputs = [for (final i in items) i.path];
    final outDir = Workspace.fresh('out').path;
    final leave = await Navigator.push<bool>(
      context,
      MaterialPageRoute(
        builder: (_) => RunPage(
          encrypt: false,
          names: [for (final i in items) i.name],
          start: (job) => decrypt(job: job, inputs: inputs, with_: with_, outputDir: outDir),
        ),
      ),
    );
    if (!mounted) return;
    if (leave == true) {
      Navigator.pop(context);
      return;
    }
    final last = AppState.recent.value.firstOrNull;
    if (last == null) return;
    final ok = {
      for (final r in last.results)
        if (r.error == null) r.input,
    };
    for (final i in [...items]) {
      if (ok.contains(i.path)) remove(i);
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final n = items.length;
    return ValueListenableBuilder(
      valueListenable: AppState.decryptByKey,
      builder: (context, byKey, _) => FormPage(
        title: s.decrypt,
        button: Pill(
          label: n > 1 ? s.decryptN.replaceAll('{n}', '$n') : s.decryptOne,
          icon: Icons.lock_open_rounded,
          onPressed: adding ? null : run,
        ),
        children: [
          ItemsSummary(items: items, onAdd: add, onRemove: remove, adding: adding),
          Segmented<bool>(
            label: s.decrypt,
            segments: [
              Segment(false, s.passphrase, Icons.password_rounded),
              Segment(true, s.privateKey, Icons.key_rounded),
            ],
            value: byKey,
            onChanged: (v) => AppState.decryptByKey.value = v,
          ),
          if (byKey) _identity(context) else _passphrase(context),
        ],
      ),
    );
  }

  Widget _passphrase(BuildContext context) {
    final s = S.current;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SectionLabel(s.passphrase),
        const SizedBox(height: 10),
        InputBox(
          controller: pass,
          hint: s.passphrase,
          obscure: !visible,
          mono: visible,
          onSubmitted: run,
          trailing: ExcludeFocus(
            child: GhostIconButton(
              icon: visible ? Icons.visibility_off_outlined : Icons.visibility_outlined,
              tooltip: visible ? s.hidePassphrase : s.showPassphrase,
              onPressed: () => setState(() => visible = !visible),
            ),
          ),
        ),
      ],
    );
  }

  Widget _identity(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return ValueListenableBuilder(
      valueListenable: AppState.identity,
      builder: (context, id, _) => Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          SectionLabel(s.privateKey),
          const SizedBox(height: 8),
          if (id != null)
            // A loaded key is never shown, only the public key it belongs to.
            Rows(
              children: [
                ItemRow(
                  icon: Icons.key_rounded,
                  tint: p.success,
                  title: s.keyLoaded,
                  subtitle: _publicHint(id),
                  trailing: TextLink(label: s.clear, onPressed: () => AppState.identity.value = null),
                ),
              ],
            )
          else
            ButtonTriple(
              buttons: [
                Pill(
                  label: s.paste,
                  icon: Icons.content_paste_rounded,
                  style: PillStyle.tinted,
                  height: 44,
                  onPressed: () async {
                    final text = (await Clipboard.getData(Clipboard.kTextPlain))?.text?.trim() ?? '';
                    if (text.isNotEmpty && context.mounted) useIdentity(text);
                  },
                ),
                Pill(
                  label: s.fromFile,
                  icon: Icons.description_outlined,
                  style: PillStyle.tinted,
                  height: 44,
                  onPressed: () async {
                    try {
                      final text = await pickText();
                      if (text != null && context.mounted) useIdentity(text);
                    } catch (e) {
                      if (context.mounted) toast(context, plainError(e));
                    }
                  },
                ),
                Pill(
                  label: s.myKey,
                  icon: Icons.person_outline_rounded,
                  style: PillStyle.tinted,
                  height: 44,
                  // Every saved key at once: age tries each against the file.
                  onPressed: () {
                    final mine = Keyring.keys.value;
                    if (mine.isEmpty) return toast(context, s.noMyKey);
                    AppState.identity.value = [for (final k in mine) k.identity.trim()].join('\n');
                  },
                ),
              ],
            ),
          const SizedBox(height: 10),
          Hint(s.identityHint),
        ],
      ),
    );
  }

  /// The public key an identity belongs to, from the `# public key:` line age-keygen
  /// writes, or the start of the secret key when there is none.
  String _publicHint(String identity) {
    final n = RegExp(r'^AGE-SECRET-KEY-', multiLine: true).allMatches(identity).length;
    if (n > 1) return S.current.keysLoaded.replaceAll('{n}', '$n');
    for (final line in identity.split('\n')) {
      final l = line.trim();
      if (l.startsWith('# public key:')) return shortKey(l.substring(13).trim());
    }
    return 'AGE-SECRET-KEY-…';
  }
}
