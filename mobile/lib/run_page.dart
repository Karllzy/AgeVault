import 'dart:async';
import 'dart:io';

import 'package:material_ui/material_ui.dart';

import 'files.dart';
import 'src/rust/api/vault.dart';
import 'strings.dart';
import 'theme.dart';
import 'widgets.dart';

/// Runs one batch: shows progress with a Cancel button, then the results, each of which
/// can be shared or saved. Pops with the results.
class RunPage extends StatefulWidget {
  const RunPage({super.key, required this.title, required this.names, required this.start});
  final String title;
  final List<String> names;
  final Future<List<ItemResult>> Function(Job job) start;

  @override
  State<RunPage> createState() => _RunPageState();
}

class _RunPageState extends State<RunPage> {
  final job = Job();
  late final Timer timer;
  JobStatus? status;
  List<ItemResult>? results;
  Object? failure;

  @override
  void initState() {
    super.initState();
    timer = Timer.periodic(const Duration(milliseconds: 100), (_) => setState(() => status = job.status()));
    widget
        .start(job)
        .then((r) => setState(() => results = r), onError: (Object e) => setState(() => failure = e))
        .whenComplete(() => timer.cancel());
  }

  @override
  void dispose() {
    timer.cancel();
    job.cancel();
    super.dispose();
  }

  bool get running => results == null && failure == null;

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    return PopScope(
      canPop: !running,
      onPopInvokedWithResult: (didPop, _) async {
        if (didPop) return;
        final stop = await showDialog<bool>(
          context: context,
          builder: (c) => AlertDialog(
            content: Text(s.leaveRunning),
            actions: [
              TextButton(onPressed: () => Navigator.pop(c, false), child: Text(s.cancel)),
              TextButton(onPressed: () => Navigator.pop(c, true), child: Text(s.done)),
            ],
          ),
        );
        if (stop == true) job.cancel();
      },
      child: Scaffold(
        appBar: AppBar(title: Text(running ? widget.title : s.results), automaticallyImplyLeading: !running),
        body: SafeArea(child: running ? _progress(context) : _results(context)),
      ),
    );
  }

  Widget _progress(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    final st = status;
    final stage = switch (st?.stage) {
      JobStage.compressing => s.stageCompressing,
      JobStage.encrypting => s.stageEncrypting,
      JobStage.decrypting => s.stageDecrypting,
      JobStage.extracting => s.stageExtracting,
      _ => s.stageStarting,
    };
    final i = (st?.item ?? 0).clamp(0, widget.names.length - 1);
    final n = widget.names.length;
    return Padding(
      padding: const EdgeInsets.all(24),
      child: Column(
        children: [
          const Spacer(),
          Text(
            widget.names[i],
            textAlign: TextAlign.center,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(fontSize: 17, fontWeight: FontWeight.w600, color: p.ink),
          ),
          const SizedBox(height: 6),
          Text(n > 1 ? '$stage · ${i + 1} / $n' : stage, style: TextStyle(color: p.ink2)),
          const SizedBox(height: 20),
          ClipRRect(
            borderRadius: BorderRadius.circular(4),
            child: LinearProgressIndicator(value: st?.fraction, minHeight: 8),
          ),
          const Spacer(),
          OutlinedButton(onPressed: job.cancel, child: Text(s.cancel)),
        ],
      ),
    );
  }

  Widget _results(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    if (failure != null) {
      return _done(context, [
        Card(
          child: ListTile(
            leading: Icon(Icons.error_outline, color: p.danger),
            title: Text(plainError(failure!)),
          ),
        ),
      ]);
    }
    final r = results!;
    final ok = r.where((x) => x.error == null).length;
    return _done(context, [
      Padding(
        padding: const EdgeInsets.fromLTRB(4, 0, 4, 12),
        child: Text(
          s.summary.replaceAll('{ok}', '$ok').replaceAll('{fail}', '${r.length - ok}'),
          style: TextStyle(color: p.ink2),
        ),
      ),
      Card(
        child: Column(
          children: [
            for (final (i, item) in r.indexed) ...[
              if (i > 0) Divider(indent: 56, height: 1, color: p.hairline),
              _ResultTile(item: item),
            ],
          ],
        ),
      ),
      if (ok > 1) ...[
        const SizedBox(height: 16),
        OutlinedButton.icon(
          onPressed: () => shareFiles([
            for (final x in r.where((x) => x.error == null))
              if (x.isDir) ...filesUnder(x.output!).map((f) => f.path) else x.output!,
          ]),
          icon: const Icon(Icons.ios_share),
          label: Text('${s.share} ($ok)'),
        ),
      ],
    ]);
  }

  Widget _done(BuildContext context, List<Widget> children) => Column(
    children: [
      Expanded(
        child: ListView(padding: const EdgeInsets.all(16), children: children),
      ),
      Padding(
        padding: const EdgeInsets.all(16),
        child: FilledButton(onPressed: () => Navigator.pop(context, results), child: Text(S.current.done)),
      ),
    ],
  );
}

class _ResultTile extends StatelessWidget {
  const _ResultTile({required this.item});
  final ItemResult item;

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    if (item.error != null) {
      return ListTile(
        leading: Icon(
          item.error == ItemError.cancelled ? Icons.remove_circle_outline : Icons.error_outline,
          color: item.error == ItemError.cancelled ? p.ink3 : p.danger,
        ),
        title: Text(baseName(item.input), maxLines: 1, overflow: TextOverflow.ellipsis),
        subtitle: Text(errorText(item), style: TextStyle(color: p.danger)),
      );
    }
    final out = item.output!;
    final files = item.isDir ? filesUnder(out) : const <File>[];
    return ListTile(
      leading: Icon(item.isDir ? Icons.folder_outlined : Icons.check_circle_outline, color: p.success),
      title: Text(baseName(out), maxLines: 1, overflow: TextOverflow.ellipsis),
      subtitle: Text(
        item.isDir ? s.folderFiles.replaceAll('{n}', '${files.length}') : formatSize(item.size.toInt()),
      ),
      trailing: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          IconButton(
            tooltip: s.share,
            icon: const Icon(Icons.ios_share),
            onPressed: () => shareFiles(item.isDir ? [for (final f in files) f.path] : [out]),
          ),
          if (!item.isDir)
            IconButton(
              tooltip: s.save,
              icon: const Icon(Icons.save_alt),
              onPressed: () async {
                if (await saveFile(out) && context.mounted) toast(context, s.saved);
              },
            ),
        ],
      ),
    );
  }
}
