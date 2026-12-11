import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'files.dart';
import 'src/rust/api/vault.dart';
import 'strings.dart';
import 'theme.dart';

void toast(BuildContext context, String message) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(message)));
}

/// A titled group, as in the desktop app's grouped lists.
class Section extends StatelessWidget {
  const Section({super.key, required this.title, this.trailing, required this.child});
  final String title;
  final Widget? trailing;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Padding(
      padding: const EdgeInsets.only(bottom: 20),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(4, 0, 0, 6),
            child: Row(
              children: [
                Expanded(
                  child: Text(
                    title.toUpperCase(),
                    style: TextStyle(fontSize: 13, color: p.ink2, letterSpacing: 0.4),
                  ),
                ),
                ?trailing,
              ],
            ),
          ),
          Card(child: child),
        ],
      ),
    );
  }
}

/// The list of picked files, with add / remove / clear.
class ItemsCard extends StatelessWidget {
  const ItemsCard({
    super.key,
    required this.items,
    required this.loading,
    required this.emptyText,
    required this.onAdd,
    required this.onRemove,
    required this.onClear,
  });
  final List<Picked> items;
  final bool loading;
  final String emptyText;
  final VoidCallback onAdd;
  final void Function(Picked) onRemove;
  final VoidCallback onClear;

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    return Section(
      title: items.isEmpty
          ? s.addFiles
          : '${items.length} · ${formatSize(items.fold(0, (a, i) => a + i.size))}',
      trailing: items.isEmpty ? null : TextButton(onPressed: loading ? null : onClear, child: Text(s.clear)),
      child: Column(
        children: [
          if (items.isEmpty && !loading)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 24, 16, 8),
              child: Text(
                emptyText,
                textAlign: TextAlign.center,
                style: TextStyle(color: p.ink2),
              ),
            ),
          for (final item in items) ...[
            ListTile(
              leading: Icon(Icons.insert_drive_file_outlined, color: p.accent),
              title: Text(item.name, maxLines: 1, overflow: TextOverflow.ellipsis),
              subtitle: Text(formatSize(item.size)),
              trailing: IconButton(
                tooltip: s.remove,
                icon: const Icon(Icons.close),
                onPressed: loading ? null : () => onRemove(item),
              ),
            ),
            Divider(indent: 56, height: 1, color: p.hairline),
          ],
          if (loading)
            Padding(
              padding: const EdgeInsets.all(16),
              child: Row(
                children: [
                  const SizedBox.square(dimension: 18, child: CircularProgressIndicator(strokeWidth: 2)),
                  const SizedBox(width: 12),
                  Text(s.preparing, style: TextStyle(color: p.ink2)),
                ],
              ),
            ),
          Padding(
            padding: const EdgeInsets.all(12),
            child: OutlinedButton.icon(
              onPressed: loading ? null : onAdd,
              icon: const Icon(Icons.add),
              label: Text(s.addFiles),
            ),
          ),
        ],
      ),
    );
  }
}

/// Passphrase or keys.
class ModeSwitch extends StatelessWidget {
  const ModeSwitch({super.key, required this.byKey, required this.keyLabel});
  final ValueNotifier<bool> byKey;
  final String keyLabel;

  @override
  Widget build(BuildContext context) {
    return ValueListenableBuilder(
      valueListenable: byKey,
      builder: (context, value, _) => SegmentedButton<bool>(
        showSelectedIcon: false,
        segments: [
          ButtonSegment(value: false, label: Text(S.current.passphrase), icon: const Icon(Icons.password)),
          ButtonSegment(value: true, label: Text(keyLabel), icon: const Icon(Icons.key_outlined)),
        ],
        selected: {value},
        onSelectionChanged: (v) => byKey.value = v.single,
      ),
    );
  }
}

/// A passphrase field with show/hide and, when [withHelpers], a strength meter, a
/// Suggest button and a confirmation field (only while the passphrase is hidden).
class PassphraseField extends StatefulWidget {
  const PassphraseField({
    super.key,
    required this.controller,
    this.confirm,
    this.withHelpers = false,
    this.onSubmitted,
    required this.visible,
  });
  final TextEditingController controller;
  final TextEditingController? confirm;
  final bool withHelpers;
  final VoidCallback? onSubmitted;

  /// Whether the passphrase is shown; a shown passphrase needs no confirmation.
  final ValueNotifier<bool> visible;

  @override
  State<PassphraseField> createState() => _PassphraseFieldState();
}

class _PassphraseFieldState extends State<PassphraseField> {
  @override
  void initState() {
    super.initState();
    widget.controller.addListener(_changed);
    widget.visible.addListener(_changed);
  }

  @override
  void dispose() {
    widget.controller.removeListener(_changed);
    widget.visible.removeListener(_changed);
    super.dispose();
  }

  void _changed() => setState(() {});

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    final p = Palette.of(context);
    final visible = widget.visible.value;
    final strength = widget.withHelpers ? passphraseStrength(pass: widget.controller.text) : null;
    final colors = [p.danger, p.warning, p.accent, p.success];
    return Padding(
      padding: const EdgeInsets.all(12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          TextField(
            controller: widget.controller,
            obscureText: !visible,
            autocorrect: false,
            enableSuggestions: false,
            keyboardType: visible ? TextInputType.visiblePassword : null,
            textInputAction: widget.confirm != null && !visible ? TextInputAction.next : TextInputAction.done,
            onSubmitted: (_) => widget.confirm != null && !visible ? null : widget.onSubmitted?.call(),
            decoration: InputDecoration(
              hintText: s.passphrase,
              // Out of the focus order, so "next" on the keyboard goes to the confirmation field.
              suffixIcon: ExcludeFocus(
                child: IconButton(
                  icon: Icon(visible ? Icons.visibility_off_outlined : Icons.visibility_outlined),
                  onPressed: () => widget.visible.value = !visible,
                ),
              ),
            ),
          ),
          if (widget.confirm != null && !visible) ...[
            const SizedBox(height: 8),
            TextField(
              controller: widget.confirm,
              obscureText: true,
              autocorrect: false,
              enableSuggestions: false,
              onSubmitted: (_) => widget.onSubmitted?.call(),
              decoration: InputDecoration(hintText: s.confirmPassphrase),
            ),
          ],
          if (widget.withHelpers) ...[
            const SizedBox(height: 10),
            Row(
              children: [
                for (var i = 0; i < 4; i++)
                  Expanded(
                    child: Container(
                      height: 4,
                      margin: const EdgeInsets.only(right: 4),
                      decoration: BoxDecoration(
                        color: strength != null && i <= strength ? colors[strength] : p.fill,
                        borderRadius: BorderRadius.circular(2),
                      ),
                    ),
                  ),
                const SizedBox(width: 8),
                SizedBox(
                  width: 56,
                  child: Text(
                    strength == null ? '' : s.strength[strength],
                    style: TextStyle(fontSize: 13, color: strength == null ? p.ink3 : colors[strength]),
                  ),
                ),
                TextButton.icon(
                  onPressed: () {
                    final pass = suggestPassphrase();
                    widget.controller.text = pass;
                    widget.confirm?.text = pass;
                    widget.visible.value = true;
                  },
                  icon: const Icon(Icons.auto_awesome_outlined, size: 18),
                  label: Text(s.suggest),
                ),
              ],
            ),
          ],
        ],
      ),
    );
  }
}

/// A multi-line key field with Paste (and optionally Load from file).
class KeyTextField extends StatelessWidget {
  const KeyTextField({
    super.key,
    required this.controller,
    required this.hint,
    this.obscure = false,
    this.onLoad,
    this.status,
  });
  final TextEditingController controller;
  final String hint;
  final bool obscure;
  final VoidCallback? onLoad;
  final Widget? status;

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    return Padding(
      padding: const EdgeInsets.all(12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          TextField(
            controller: controller,
            minLines: 3,
            maxLines: 6,
            autocorrect: false,
            enableSuggestions: false,
            style: const TextStyle(fontFamily: 'monospace', fontSize: 13),
            decoration: InputDecoration(hintText: hint),
          ),
          const SizedBox(height: 8),
          Row(
            children: [
              if (status != null) Expanded(child: status!) else const Spacer(),
              TextButton.icon(
                onPressed: () async {
                  final data = await Clipboard.getData(Clipboard.kTextPlain);
                  final text = data?.text?.trim();
                  if (text == null || text.isEmpty) return;
                  final cur = controller.text.trim();
                  controller.text = obscure || cur.isEmpty ? text : '$cur\n$text';
                },
                icon: const Icon(Icons.content_paste, size: 18),
                label: Text(s.paste),
              ),
              if (onLoad != null)
                TextButton.icon(
                  onPressed: onLoad,
                  icon: const Icon(Icons.file_open_outlined, size: 18),
                  label: Text(s.loadFromFile),
                ),
            ],
          ),
        ],
      ),
    );
  }
}

/// The text for a failed item.
String errorText(ItemResult r) {
  final s = S.current;
  return switch (r.error) {
    ItemError.wrongKey => s.errWrongKey,
    ItemError.needsPassphrase => s.errNeedsPassphrase,
    ItemError.needsIdentity => s.errNeedsIdentity,
    ItemError.cancelled => s.errCancelled,
    _ => r.message ?? '',
  };
}

/// An error from Rust without the `AnyhowException(…)` wrapper.
String plainError(Object e) {
  final t = e.toString();
  const prefix = 'AnyhowException(';
  return t.startsWith(prefix) ? t.substring(prefix.length, t.length - 1) : t;
}
