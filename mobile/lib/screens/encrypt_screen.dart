import 'dart:io';

import 'package:material_ui/material_ui.dart';

import '../files.dart';
import '../run_page.dart';
import '../src/rust/api/vault.dart';
import '../state.dart';
import '../strings.dart';
import '../theme.dart';
import '../widgets.dart';

class EncryptScreen extends StatefulWidget {
  const EncryptScreen({super.key});

  @override
  State<EncryptScreen> createState() => _EncryptScreenState();
}

class _EncryptScreenState extends State<EncryptScreen> {
  final items = <Picked>[];
  bool loading = false;
  final pass = TextEditingController();
  final confirm = TextEditingController();
  final visible = ValueNotifier(false);
  bool pack = false;
  final packName = TextEditingController(text: 'AgeVault');
  FolderFormat format = FolderFormat.zip;

  @override
  void initState() {
    super.initState();
    AppState.toEncrypt.addListener(_takeShared);
    items.addAll(AppState.toEncrypt.value);
    AppState.toEncrypt.value = const [];
  }

  @override
  void dispose() {
    AppState.toEncrypt.removeListener(_takeShared);
    super.dispose();
  }

  /// Moves files other apps shared into this page's list.
  void _takeShared() {
    final shared = AppState.toEncrypt.value;
    if (shared.isEmpty) return;
    AppState.toEncrypt.value = const [];
    setState(() => items.addAll(shared));
  }

  Future<void> add() async {
    setState(() => loading = true);
    try {
      final picked = await pickFiles();
      setState(() => items.addAll(picked));
    } catch (e) {
      if (mounted) toast(context, '$e');
    } finally {
      if (mounted) setState(() => loading = false);
    }
  }

  void remove(Picked p) => setState(() {
    items.remove(p);
    p.delete();
  });

  void clear() => setState(() {
    for (final p in items) {
      p.delete();
    }
    items.clear();
  });

  Future<void> run() async {
    final s = S.current;
    FocusScope.of(context).unfocus();
    if (items.isEmpty) return toast(context, s.errNoItems);

    final EncryptWith with_;
    final byKey = AppState.encryptByKey.value;
    if (byKey) {
      try {
        if (checkRecipients(text: AppState.recipients.text).isEmpty) return toast(context, s.errNoRecipients);
      } catch (e) {
        return toast(context, plainError(e));
      }
      with_ = EncryptWith.recipients(AppState.recipients.text);
    } else {
      if (pass.text.isEmpty) return toast(context, s.errPassEmpty);
      if (!visible.value && pass.text != confirm.text) return toast(context, s.errPassMismatch);
      with_ = EncryptWith.passphrase(pass.text);
    }

    // To pack, the files are moved into one folder, which the core archives; they are
    // moved back afterwards so the list stays valid.
    final packing = pack && items.length > 1;
    final moves = <(String, String)>[];
    List<String> inputs = [for (final i in items) i.path];
    if (packing) {
      final name = _safe(packName.text.trim().isEmpty ? 'AgeVault' : packName.text.trim());
      final dir = Directory('${Workspace.fresh('pack').path}/$name')..createSync();
      final used = <String>{};
      for (final i in items) {
        var n = i.name;
        for (var k = 1; !used.add(n.toLowerCase()); k++) {
          final dot = i.name.lastIndexOf('.');
          n = dot > 0 ? '${i.name.substring(0, dot)} ($k)${i.name.substring(dot)}' : '${i.name} ($k)';
        }
        final to = '${dir.path}/$n';
        File(i.path).renameSync(to);
        moves.add((to, i.path));
      }
      inputs = [dir.path];
    }

    final outDir = Workspace.fresh('out').path;
    List<ItemResult>? results;
    await Navigator.push(
      context,
      MaterialPageRoute(
        builder: (_) => RunPage(
          title: s.encrypt,
          names: [for (final i in inputs) baseName(i)],
          start: (job) async {
            try {
              return results = await encrypt(
                job: job,
                inputs: inputs,
                with_: with_,
                format: format,
                outputDir: outDir,
              );
            } finally {
              for (final (from, to) in moves) {
                File(from).renameSync(to);
              }
            }
          },
        ),
      ),
    );
    final done = results;
    if (done == null || !mounted) return;
    final ok = done.where((r) => r.error == null).map((r) => r.input).toSet();
    if (ok.isNotEmpty && byKey) AppState.rememberRecipients();
    for (final i in [...items]) {
      if (packing ? ok.isNotEmpty : ok.contains(i.path)) remove(i);
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(s.tabEncrypt)),
      body: SafeArea(
        child: Column(
          children: [
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
                children: [
                  ItemsCard(
                    items: items,
                    loading: loading,
                    emptyText: s.encryptEmpty,
                    onAdd: add,
                    onRemove: remove,
                    onClear: clear,
                  ),
                  if (items.length > 1)
                    Card(
                      margin: const EdgeInsets.only(bottom: 20),
                      child: Column(
                        children: [
                          SwitchListTile(
                            value: pack,
                            onChanged: (v) => setState(() => pack = v),
                            title: Text(s.packTogether),
                            subtitle: Text(s.packHint, style: TextStyle(color: p.ink2)),
                          ),
                          if (pack)
                            Padding(
                              padding: const EdgeInsets.fromLTRB(12, 0, 12, 12),
                              child: Row(
                                children: [
                                  Expanded(
                                    child: TextField(
                                      controller: packName,
                                      decoration: InputDecoration(
                                        hintText: s.archiveName,
                                        prefixIcon: const Icon(Icons.inventory_2_outlined),
                                      ),
                                    ),
                                  ),
                                  const SizedBox(width: 12),
                                  SegmentedButton<FolderFormat>(
                                    showSelectedIcon: false,
                                    segments: const [
                                      ButtonSegment(value: FolderFormat.zip, label: Text('ZIP')),
                                      ButtonSegment(value: FolderFormat.sevenZ, label: Text('7z')),
                                    ],
                                    selected: {format},
                                    onSelectionChanged: (v) => setState(() => format = v.single),
                                  ),
                                ],
                              ),
                            ),
                        ],
                      ),
                    ),
                  Padding(
                    padding: const EdgeInsets.only(bottom: 12),
                    child: ModeSwitch(byKey: AppState.encryptByKey, keyLabel: s.publicKeys),
                  ),
                  ValueListenableBuilder(
                    valueListenable: AppState.encryptByKey,
                    builder: (context, byKey, _) => byKey
                        ? Card(
                            child: KeyTextField(
                              controller: AppState.recipients,
                              hint: s.recipientsPlaceholder,
                              status: ValueListenableBuilder(
                                valueListenable: AppState.recipients,
                                builder: (context, v, _) => _RecipientStatus(text: v.text),
                              ),
                            ),
                          )
                        : Card(
                            child: PassphraseField(
                              controller: pass,
                              confirm: confirm,
                              visible: visible,
                              withHelpers: true,
                              onSubmitted: run,
                            ),
                          ),
                  ),
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
              child: FilledButton(
                onPressed: loading ? null : run,
                child: Text(items.length > 1 && !pack ? '${s.encrypt} (${items.length})' : s.encrypt),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _RecipientStatus extends StatelessWidget {
  const _RecipientStatus({required this.text});
  final String text;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    if (text.trim().isEmpty) return const SizedBox();
    try {
      final keys = checkRecipients(text: text);
      if (keys.isEmpty) return const SizedBox();
      return Text(
        S.current.recipientsOk.replaceAll('{n}', '${keys.length}'),
        style: TextStyle(color: p.success, fontSize: 13),
      );
    } catch (e) {
      return Text(
        plainError(e),
        maxLines: 2,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(color: p.danger, fontSize: 13),
      );
    }
  }
}

String _safe(String name) => name.replaceAll(RegExp(r'[/\\:*?"<>|]'), '_');
