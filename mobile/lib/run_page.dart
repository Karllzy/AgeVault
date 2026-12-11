import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'files.dart';
import 'keyring.dart';
import 'screens/keys_screen.dart';
import 'src/rust/api/vault.dart';
import 'state.dart';
import 'strings.dart';
import 'theme.dart';
import 'ui.dart';

/// Runs one batch: shows progress with a Cancel button, then the Done page, where the
/// results are saved or shared. Pops with true to go back to the Vault, or false to go
/// back to the form (after a failure, to try again).
///
/// [RunPage.view] shows the Done page of a batch that already ran, from Recent.
class RunPage extends StatefulWidget {
  const RunPage({
    super.key,
    required this.encrypt,
    required this.names,
    required Future<List<ItemResult>> Function(Job job) this.start,
    this.keys = const [],
    this.packedAs,
  }) : batch = null;

  RunPage.view(Batch this.batch, {super.key})
    : encrypt = batch.encrypt,
      names = batch.names,
      start = null,
      keys = batch.keys,
      packedAs = batch.packedAs;

  final bool encrypt;
  final List<String> names;
  final Future<List<ItemResult>> Function(Job job)? start;
  final List<String> keys;
  final String? packedAs;
  final Batch? batch;

  @override
  State<RunPage> createState() => _RunPageState();
}

class _RunPageState extends State<RunPage> {
  final job = Job();
  Timer? timer;
  JobStatus? status;
  Batch? batch;
  Object? failure;

  @override
  void initState() {
    super.initState();
    batch = widget.batch;
    final start = widget.start;
    if (start == null) return;
    timer = Timer.periodic(const Duration(milliseconds: 100), (_) => setState(() => status = job.status()));
    start(job)
        .then(
          (r) {
            final b = Batch(
              encrypt: widget.encrypt,
              names: widget.names,
              results: r,
              keys: widget.keys,
              packedAs: widget.packedAs,
            );
            AppState.addRecent(b);
            if (mounted) setState(() => batch = b);
          },
          onError: (Object e) {
            if (mounted) setState(() => failure = e);
          },
        )
        .whenComplete(() => timer?.cancel());
  }

  @override
  void dispose() {
    timer?.cancel();
    if (running) job.cancel();
    super.dispose();
  }

  bool get running => batch == null && failure == null;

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
              TextButton(onPressed: () => Navigator.pop(c, false), child: Text(s.keepGoing)),
              TextButton(onPressed: () => Navigator.pop(c, true), child: Text(s.stop)),
            ],
          ),
        );
        if (stop == true) job.cancel();
      },
      child: Scaffold(body: SafeArea(child: running ? _progress(context) : _done(context))),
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
    final n = widget.names.length;
    final i = (st?.item ?? 0).clamp(0, n - 1);
    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 0, 20, 16),
      child: Column(
        children: [
          NavHeader(title: widget.encrypt ? s.encrypt : s.decrypt),
          const Spacer(),
          SizedBox.square(
            dimension: 92,
            child: Stack(
              alignment: Alignment.center,
              children: [
                SizedBox.square(
                  dimension: 92,
                  child: CircularProgressIndicator(
                    value: st?.fraction,
                    strokeWidth: 5,
                    backgroundColor: p.fill,
                    strokeCap: StrokeCap.round,
                  ),
                ),
                Icon(
                  widget.encrypt ? Icons.lock_outline_rounded : Icons.lock_open_rounded,
                  size: 40,
                  color: p.accent,
                ),
              ],
            ),
          ),
          const SizedBox(height: 22),
          Text(
            widget.names[i],
            textAlign: TextAlign.center,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(fontSize: 20, fontWeight: FontWeight.w700, color: p.ink),
          ),
          const SizedBox(height: 6),
          Text(n > 1 ? '$stage · ${i + 1} / $n' : '$stage…', style: TextStyle(fontSize: 15, color: p.ink2)),
          const Spacer(flex: 2),
          Pill(label: s.cancel, style: PillStyle.secondary, onPressed: job.cancel),
        ],
      ),
    );
  }

  Widget _done(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    final results = batch?.results ?? const <ItemResult>[];
    final ok = [
      for (final r in results)
        if (r.error == null) r,
    ];
    final failed = results.length - ok.length + (failure != null ? 1 : 0);
    final viewing = widget.batch != null;

    final String title;
    final IconData icon;
    final Color color;
    if (ok.isEmpty) {
      title = widget.encrypt ? s.failedEncrypt : s.failedDecrypt;
      icon = Icons.error_outline_rounded;
      color = p.danger;
    } else if (failed > 0) {
      title = s.partial.replaceAll('{ok}', '${ok.length}').replaceAll('{fail}', '$failed');
      icon = Icons.warning_amber_rounded;
      color = p.warning;
    } else {
      final n = ok.length;
      title = widget.encrypt
          ? (n == 1 ? s.encryptedOne : s.encryptedN.replaceAll('{n}', '$n'))
          : (n == 1 ? s.decryptedOne : s.decryptedN.replaceAll('{n}', '$n'));
      icon = Icons.check_circle_outline_rounded;
      color = p.success;
    }
    final foot = !widget.encrypt
        ? s.footDecrypt
        : widget.keys.isNotEmpty
        ? s.footEncKeys
        : s.footEncPass;
    final outputs = [for (final r in ok) r.output!];

    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 8),
          child: NavHeader(
            back: failed > 0 && !viewing ? s.back : null,
            onBack: () => Navigator.pop(context, false),
            trailing: TextLink(
              label: s.done,
              weight: FontWeight.w600,
              size: 17,
              onPressed: () => Navigator.pop(context, true),
            ),
          ),
        ),
        Expanded(
          child: ListView(
            padding: const EdgeInsets.fromLTRB(20, 6, 20, 20),
            children: [
              Center(
                child: RoundBadge(icon: icon, color: color),
              ),
              const SizedBox(height: 14),
              Text(
                title,
                textAlign: TextAlign.center,
                style: TextStyle(
                  fontSize: 26,
                  fontWeight: FontWeight.w700,
                  letterSpacing: -0.3,
                  color: p.ink,
                ),
              ),
              const SizedBox(height: 6),
              Text(
                ok.isEmpty ? s.failedBody : s.doneBody,
                textAlign: TextAlign.center,
                style: TextStyle(fontSize: 15, height: 1.4, color: p.ink2),
              ),
              const SizedBox(height: 26),
              Rows(
                children: [
                  if (failure != null)
                    ItemRow(
                      icon: Icons.error_outline_rounded,
                      tint: p.danger,
                      title: widget.names.length == 1 ? widget.names.single : s.failedMeta,
                      subtitle: plainError(failure!),
                      subtitleColor: p.danger,
                    ),
                  for (final r in results) _row(context, r),
                ],
              ),
              if (ok.isNotEmpty) ...[
                const SizedBox(height: 26),
                // Encrypted to a key made here whose private key has no backup yet: the
                // files are lost with the phone, so say so until it is backed up.
                ValueListenableBuilder(
                  valueListenable: Keyring.keys,
                  builder: (context, _, _) =>
                      switch (widget.encrypt ? Keyring.notBackedUp(widget.keys) : []) {
                        [final k, ...] => _BackupCard(k),
                        _ => Hint(foot, center: true),
                      },
                ),
              ],
            ],
          ),
        ),
        if (ok.isNotEmpty)
          Padding(
            padding: const EdgeInsets.fromLTRB(20, 10, 20, 16),
            child: Column(
              children: [
                Pill(
                  label: s.saveToFiles,
                  icon: Icons.folder_outlined,
                  onPressed: () async {
                    try {
                      final n = await saveAll(outputs);
                      if (n > 0 && context.mounted) {
                        toast(context, n == 1 ? s.saved : s.savedN.replaceAll('{n}', '$n'));
                      }
                    } catch (e) {
                      if (context.mounted) toast(context, plainError(e));
                    }
                  },
                ),
                const SizedBox(height: 10),
                Pill(
                  label: s.shareAll,
                  icon: Icons.ios_share_rounded,
                  style: PillStyle.secondary,
                  onPressed: () => shareFiles([
                    for (final r in ok)
                      if (r.isDir) ...filesUnder(r.output!).map((f) => f.path) else r.output!,
                  ]),
                ),
              ],
            ),
          ),
      ],
    );
  }

  Widget _row(BuildContext context, ItemResult r) {
    final s = S.current;
    final p = Palette.of(context);
    if (r.error != null) {
      final cancelled = r.error == ItemError.cancelled;
      return ItemRow(
        icon: cancelled ? Icons.remove_circle_outline_rounded : Icons.error_outline_rounded,
        tint: cancelled ? p.ink3 : p.danger,
        title: baseName(r.input),
        subtitle: errorText(r),
        subtitleColor: cancelled ? p.ink3 : p.danger,
      );
    }
    final out = r.output!;
    final name = baseName(out);
    // A folder is always packed, even without "Pack into one archive".
    final input = baseName(r.input);
    final packed =
        widget.packedAs ??
        (!widget.encrypt
            ? null
            : name == '$input.zip.age'
            ? 'ZIP'
            : name == '$input.7z.age'
            ? '7z'
            : null);
    final meta = r.isDir
        ? s.folderMeta.replaceAll('{n}', '${filesUnder(out).length}')
        : [
            formatSize(r.size.toInt()),
            if (packed != null) s.packedAs.replaceAll('{fmt}', packed),
          ].join(' · ');
    return ItemRow(
      icon: widget.encrypt ? Icons.lock_outline_rounded : itemIcon(isDir: r.isDir, name: name),
      title: name,
      subtitle: meta,
      onTap: () => shareFiles(r.isDir ? [for (final f in filesUnder(out)) f.path] : [out]),
      trailing: Padding(
        padding: const EdgeInsets.only(right: 8),
        child: Icon(Icons.check_rounded, size: 22, color: p.success),
      ),
    );
  }
}

/// "Back up your private key", shown on the Done page while [k] has no backup.
class _BackupCard extends StatelessWidget {
  const _BackupCard(this.k);
  final SavedKey k;

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 14, 16, 14),
      decoration: BoxDecoration(
        color: p.warning.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(16),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(Icons.warning_amber_rounded, size: 24, color: p.warning),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      s.backupTitle,
                      style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700, color: p.ink),
                    ),
                    const SizedBox(height: 4),
                    Text(
                      s.backupBody.replaceAll('{key}', shortKey(k.publicKey, head: 12, tail: 5)),
                      style: TextStyle(fontSize: 14, height: 1.36, color: p.ink),
                    ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Pill(
            label: s.backupButton,
            height: 40,
            style: PillStyle.warning,
            onPressed: () => backUpPrivateKey(context, k),
          ),
        ],
      ),
    );
  }
}
