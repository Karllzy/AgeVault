import 'package:material_ui/material_ui.dart';

import '../files.dart';
import '../run_page.dart';
import '../src/rust/api/vault.dart';
import '../state.dart';
import '../strings.dart';
import '../theme.dart';
import '../widgets.dart';

class DecryptScreen extends StatefulWidget {
  const DecryptScreen({super.key});

  @override
  State<DecryptScreen> createState() => _DecryptScreenState();
}

class _DecryptScreenState extends State<DecryptScreen> {
  final items = <Picked>[];
  bool loading = false;
  final pass = TextEditingController();
  final visible = ValueNotifier(false);

  @override
  void initState() {
    super.initState();
    AppState.toDecrypt.addListener(_takeShared);
    items.addAll(AppState.toDecrypt.value);
    AppState.toDecrypt.value = const [];
  }

  @override
  void dispose() {
    AppState.toDecrypt.removeListener(_takeShared);
    super.dispose();
  }

  /// Moves files other apps shared into this page's list.
  void _takeShared() {
    final shared = AppState.toDecrypt.value;
    if (shared.isEmpty) return;
    AppState.toDecrypt.value = const [];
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

  Future<void> loadKey() async {
    try {
      final text = await pickText();
      if (text == null || !mounted) return;
      checkIdentity(text: text);
      AppState.identity.text = text.trim();
      toast(context, S.current.keyLoaded);
    } catch (e) {
      if (mounted) toast(context, plainError(e));
    }
  }

  Future<void> run() async {
    final s = S.current;
    FocusScope.of(context).unfocus();
    if (items.isEmpty) return toast(context, s.errNoItems);

    final DecryptWith with_;
    if (AppState.decryptByKey.value) {
      if (AppState.identity.text.trim().isEmpty) return toast(context, s.errNoIdentity);
      try {
        checkIdentity(text: AppState.identity.text);
      } catch (e) {
        return toast(context, plainError(e));
      }
      with_ = DecryptWith.identity(AppState.identity.text);
    } else {
      if (pass.text.isEmpty) return toast(context, s.errPassEmpty);
      with_ = DecryptWith.passphrase(pass.text);
    }

    final inputs = [for (final i in items) i.path];
    final outDir = Workspace.fresh('out').path;
    List<ItemResult>? results;
    await Navigator.push(
      context,
      MaterialPageRoute(
        builder: (_) => RunPage(
          title: s.decrypt,
          names: [for (final i in items) i.name],
          start: (job) async =>
              results = await decrypt(job: job, inputs: inputs, with_: with_, outputDir: outDir),
        ),
      ),
    );
    final done = results;
    if (done == null || !mounted) return;
    final ok = done.where((r) => r.error == null).map((r) => r.input).toSet();
    for (final i in [...items]) {
      if (ok.contains(i.path)) remove(i);
    }
  }

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return Scaffold(
      appBar: AppBar(title: Text(s.tabDecrypt)),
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
                    emptyText: s.decryptEmpty,
                    onAdd: add,
                    onRemove: remove,
                    onClear: clear,
                  ),
                  Padding(
                    padding: const EdgeInsets.only(bottom: 12),
                    child: ModeSwitch(byKey: AppState.decryptByKey, keyLabel: s.privateKey),
                  ),
                  ValueListenableBuilder(
                    valueListenable: AppState.decryptByKey,
                    builder: (context, byKey, _) => byKey
                        ? Card(
                            child: ValueListenableBuilder(
                              valueListenable: AppState.identity,
                              builder: (context, v, _) => !_isIdentity(v.text)
                                  ? KeyTextField(
                                      controller: AppState.identity,
                                      hint: s.identityPlaceholder,
                                      obscure: true,
                                      onLoad: loadKey,
                                    )
                                  // A loaded key is not shown: it stays on screen otherwise.
                                  : ListTile(
                                      leading: Icon(Icons.key, color: p.success),
                                      title: Text(s.keyLoaded),
                                      subtitle: Text(
                                        _publicHint(v.text),
                                        maxLines: 1,
                                        overflow: TextOverflow.ellipsis,
                                      ),
                                      trailing: TextButton(
                                        onPressed: () => AppState.identity.clear(),
                                        child: Text(s.clear),
                                      ),
                                    ),
                            ),
                          )
                        : Card(
                            child: PassphraseField(controller: pass, visible: visible, onSubmitted: run),
                          ),
                  ),
                ],
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
              child: FilledButton(
                onPressed: loading ? null : run,
                child: Text(items.length > 1 ? '${s.decrypt} (${items.length})' : s.decrypt),
              ),
            ),
          ],
        ),
      ),
    );
  }

  bool _isIdentity(String text) {
    if (!text.contains('AGE-SECRET-KEY-')) return false;
    try {
      checkIdentity(text: text);
      return true;
    } catch (_) {
      return false;
    }
  }

  /// The `# public key: …` line age-keygen writes, if there is one.
  String _publicHint(String identity) {
    for (final line in identity.split('\n')) {
      final l = line.trim();
      if (l.startsWith('# public key:')) return l.substring(13).trim();
    }
    return 'AGE-SECRET-KEY-…';
  }
}
