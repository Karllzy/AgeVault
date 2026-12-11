import 'dart:io';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../files.dart';
import '../run_page.dart';
import '../src/rust/api/vault.dart';
import '../state.dart';
import '../strings.dart';
import '../theme.dart';
import '../ui.dart';
import 'common.dart';

/// Encrypts the chosen items with a passphrase or to public keys.
class EncryptPage extends StatefulWidget {
  const EncryptPage({super.key, required this.items});
  final List<Picked> items;

  @override
  State<EncryptPage> createState() => _EncryptPageState();
}

class _EncryptPageState extends State<EncryptPage> {
  late final items = [...widget.items];
  bool adding = false;
  final pass = TextEditingController();
  final confirm = TextEditingController();
  final confirmFocus = FocusNode();
  bool visible = false;

  /// The passphrase Suggest made (and copied), while it is unchanged.
  String? suggested;
  bool pack = false;
  final packName = TextEditingController(text: 'AgeVault');
  FolderFormat format = FolderFormat.zip;

  @override
  void initState() {
    super.initState();
    pass.addListener(_changed);
    confirm.addListener(_changed);
    AppState.toEncrypt.addListener(_takeShared);
  }

  @override
  void dispose() {
    AppState.toEncrypt.removeListener(_takeShared);
    // The copies are plaintext: they go as soon as the page does.
    for (final i in items) {
      i.delete();
    }
    confirmFocus.dispose();
    super.dispose();
  }

  void _changed() => setState(() {});

  /// Takes files other apps share while this page is open.
  void _takeShared() {
    final shared = AppState.toEncrypt.value;
    if (shared.isEmpty) return;
    AppState.toEncrypt.value = const [];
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

  void suggest() {
    final s = suggestPassphrase();
    Clipboard.setData(ClipboardData(text: s));
    setState(() {
      pass.text = s;
      confirm.text = s;
      visible = true;
      suggested = s;
    });
  }

  bool get folders => items.any((i) => i.isDir);
  bool get packing => pack && items.length > 1;

  Future<void> run() async {
    final s = S.current;
    FocusScope.of(context).unfocus();
    final byKey = AppState.encryptByKey.value;
    final EncryptWith with_;
    var people = 0;
    if (byKey) {
      final keys = AppState.recipients.value;
      if (keys.isEmpty) return toast(context, s.errNoRecipients);
      try {
        people = checkRecipients(text: keys.join('\n')).length;
      } catch (e) {
        return toast(context, plainError(e));
      }
      with_ = EncryptWith.recipients(keys.join('\n'));
    } else {
      if (pass.text.isEmpty) return toast(context, s.errPassEmpty);
      if (pass.text != confirm.text) return toast(context, s.errPassMismatch);
      with_ = EncryptWith.passphrase(pass.text);
    }

    // To pack, the items are moved into one folder, which the core archives; they are
    // moved back afterwards so the list stays valid.
    final moves = <(String, String)>[];
    var inputs = [for (final i in items) i.path];
    final pack = packing;
    if (pack) {
      final name = _safe(packName.text.trim().isEmpty ? 'AgeVault' : packName.text.trim());
      final dir = Directory('${Workspace.fresh('pack').path}/$name')..createSync();
      final used = <String>{};
      for (final i in items) {
        var n = i.name;
        for (var k = 1; !used.add(n.toLowerCase()); k++) {
          final dot = i.name.lastIndexOf('.');
          n = dot > 0 && !i.isDir
              ? '${i.name.substring(0, dot)} ($k)${i.name.substring(dot)}'
              : '${i.name} ($k)';
        }
        final to = '${dir.path}/$n';
        FileSystemEntity.isDirectorySync(i.path)
            ? Directory(i.path).renameSync(to)
            : File(i.path).renameSync(to);
        moves.add((to, i.path));
      }
      inputs = [dir.path];
    }

    final outDir = Workspace.fresh('out').path;
    final fmt = format == FolderFormat.zip ? 'ZIP' : '7z';
    final leave = await Navigator.push<bool>(
      context,
      MaterialPageRoute(
        builder: (_) => RunPage(
          encrypt: true,
          names: [for (final i in inputs) baseName(i)],
          recipients: byKey ? people : 0,
          packedAs: pack ? fmt : null,
          start: (job) async {
            try {
              final r = await encrypt(
                job: job,
                inputs: inputs,
                with_: with_,
                format: format,
                outputDir: outDir,
              );
              if (byKey && r.any((x) => x.error == null)) AppState.rememberRecipients();
              return r;
            } finally {
              for (final (from, to) in moves) {
                FileSystemEntity.isDirectorySync(from)
                    ? Directory(from).renameSync(to)
                    : File(from).renameSync(to);
              }
            }
          },
        ),
      ),
    );
    if (!mounted) return;
    if (leave == true) {
      Navigator.pop(context);
      return;
    }
    // Back to try again: keep only what failed.
    final last = AppState.recent.value.firstOrNull;
    if (last == null) return;
    final ok = {
      for (final r in last.results)
        if (r.error == null) r.input,
    };
    for (final i in [...items]) {
      if (pack ? ok.isNotEmpty : ok.contains(i.path)) remove(i);
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    return ValueListenableBuilder(
      valueListenable: AppState.encryptByKey,
      builder: (context, byKey, _) => ValueListenableBuilder(
        valueListenable: AppState.recipients,
        builder: (context, keys, _) {
          final n = items.length;
          final label = byKey && keys.isNotEmpty
              ? (keys.length == 1 ? s.encryptForOne : s.encryptForN.replaceAll('{n}', '${keys.length}'))
              : n > 1 && !packing
              ? s.encryptN.replaceAll('{n}', '$n')
              : s.encryptOne;
          return FormPage(
            title: s.encrypt,
            button: Pill(label: label, icon: Icons.lock_outline_rounded, onPressed: adding ? null : run),
            children: [
              ItemsSummary(items: items, onAdd: add, onRemove: remove, adding: adding),
              Segmented<bool>(
                label: s.encrypt,
                segments: [
                  Segment(false, s.passphrase, Icons.password_rounded),
                  Segment(true, s.publicKeys, Icons.people_outline_rounded),
                ],
                value: byKey,
                onChanged: (v) => AppState.encryptByKey.value = v,
              ),
              if (byKey) _Recipients(keys: keys) else _passphrase(context),
              if (items.length > 1 || folders) _options(context),
            ],
          );
        },
      ),
    );
  }

  Widget _passphrase(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    final match = confirm.text.isNotEmpty && confirm.text == pass.text;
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
          action: TextInputAction.next,
          onSubmitted: confirmFocus.requestFocus,
          trailing: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              ExcludeFocus(
                child: GhostIconButton(
                  icon: visible ? Icons.visibility_off_outlined : Icons.visibility_outlined,
                  tooltip: visible ? s.hidePassphrase : s.showPassphrase,
                  onPressed: () => setState(() => visible = !visible),
                ),
              ),
              ExcludeFocus(
                child: TextLink(label: s.suggest, weight: FontWeight.w600, onPressed: suggest),
              ),
            ],
          ),
        ),
        const SizedBox(height: 10),
        InputBox(
          controller: confirm,
          focusNode: confirmFocus,
          hint: s.confirmPassphrase,
          obscure: !visible,
          mono: visible,
          onSubmitted: run,
          trailing: match
              ? Padding(
                  padding: const EdgeInsets.only(right: 12),
                  child: Icon(Icons.check_circle_outline_rounded, size: 20, color: p.success),
                )
              : null,
        ),
        const SizedBox(height: 12),
        StrengthMeter(strength: passphraseStrength(pass: pass.text)),
        if (suggested != null && suggested == pass.text) ...[
          const SizedBox(height: 10),
          Hint(s.suggestedHint),
        ],
      ],
    );
  }

  Widget _options(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SectionLabel(s.options),
        const SizedBox(height: 8),
        Rows(
          indent: 16,
          children: [
            if (items.length > 1)
              OptionRow(
                label: s.packTogether,
                child: IosSwitch(
                  value: pack,
                  label: s.packTogether,
                  onChanged: (v) => setState(() => pack = v),
                ),
              ),
            if (packing)
              OptionRow(
                label: s.archiveName,
                child: TextField(
                  controller: packName,
                  textAlign: TextAlign.end,
                  autocorrect: false,
                  style: TextStyle(fontSize: 16, color: p.ink2),
                  decoration: const InputDecoration.collapsed(hintText: 'AgeVault'),
                ),
              ),
            if (folders || packing)
              OptionRow(
                label: s.folderFormat,
                child: Segmented<FolderFormat>(
                  small: true,
                  label: s.folderFormat,
                  segments: const [Segment(FolderFormat.zip, 'ZIP'), Segment(FolderFormat.sevenZ, '7z')],
                  value: format,
                  onChanged: (v) => setState(() => format = v),
                ),
              ),
          ],
        ),
      ],
    );
  }
}

/// The public keys to encrypt to, as rows, with Paste / From file / My key.
class _Recipients extends StatelessWidget {
  const _Recipients({required this.keys});
  final List<String> keys;

  void _add(BuildContext context, String text) {
    try {
      final found = [for (final r in checkRecipients(text: text)) r.key];
      if (found.isEmpty) return toast(context, S.current.errNoRecipients);
      if (AppState.addRecipients(found) == 0) toast(context, S.current.alreadyAdded);
    } catch (e) {
      toast(context, plainError(e));
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    List<RecipientInfo> infos;
    try {
      infos = checkRecipients(text: keys.join('\n'));
    } catch (_) {
      infos = const [];
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SectionLabel(
          s.recipients,
          trailing: AppState.recipientsRemembered && keys.isNotEmpty
              ? Text(s.remembered, style: TextStyle(fontSize: 13, color: p.ink3))
              : null,
        ),
        const SizedBox(height: 8),
        if (keys.isEmpty)
          Group(
            padding: const EdgeInsets.all(16),
            child: Text(s.noRecipients, style: TextStyle(fontSize: 15, color: p.ink2)),
          )
        else
          Rows(
            children: [
              for (final (i, k) in keys.indexed)
                ItemRow(
                  icon: Icons.key_rounded,
                  title: shortKey(k),
                  mono: true,
                  subtitle: i < infos.length ? keyKindLabel(infos[i].kind) : null,
                  trailing: GhostIconButton(
                    icon: Icons.close_rounded,
                    tooltip: s.removeKey,
                    onPressed: () => AppState.recipients.value = [...keys]..removeAt(i),
                  ),
                ),
            ],
          ),
        const SizedBox(height: 12),
        ButtonTriple(
          buttons: [
            Pill(
              label: s.paste,
              icon: Icons.content_paste_rounded,
              style: PillStyle.tinted,
              height: 44,
              onPressed: () async {
                final text = (await Clipboard.getData(Clipboard.kTextPlain))?.text?.trim() ?? '';
                if (text.isNotEmpty && context.mounted) _add(context, text);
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
                  if (text != null && context.mounted) _add(context, text);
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
              onPressed: () {
                final mine = AppState.myKey.value;
                if (mine == null) return toast(context, s.noMyKey);
                if (AppState.addRecipients([mine.publicKey]) == 0) toast(context, s.alreadyAdded);
              },
            ),
          ],
        ),
        const SizedBox(height: 10),
        Hint(s.recipientsHint),
      ],
    );
  }
}

String _safe(String name) => name.replaceAll(RegExp(r'[/\\:*?"<>|]'), '_');
