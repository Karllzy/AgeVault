import 'package:material_ui/material_ui.dart';

import '../files.dart';
import '../strings.dart';
import '../theme.dart';
import '../ui.dart';

/// A pushed Encrypt or Decrypt page: header, scrolling body, one button at the bottom.
class FormPage extends StatelessWidget {
  const FormPage({super.key, required this.title, required this.children, required this.button});
  final String title;
  final List<Widget> children;
  final Widget button;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        child: Column(
          children: [
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 8),
              child: NavHeader(back: S.current.tabVault, title: title),
            ),
            Expanded(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(20, 8, 20, 20),
                children: [
                  for (final (i, c) in children.indexed) ...[if (i > 0) const SizedBox(height: 18), c],
                ],
              ),
            ),
            Padding(padding: const EdgeInsets.fromLTRB(20, 10, 20, 16), child: button),
          ],
        ),
      ),
    );
  }
}

/// The card at the top of a form: what is about to be encrypted or decrypted, with a
/// button to add more. Tapping it lists the items so they can be removed.
class ItemsSummary extends StatelessWidget {
  const ItemsSummary({
    super.key,
    required this.items,
    required this.onAdd,
    required this.onRemove,
    this.adding = false,
  });
  final List<Picked> items;
  final VoidCallback onAdd;
  final void Function(Picked) onRemove;
  final bool adding;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    final s = S.current;
    final (first, more) = namesTitle([for (final i in items) i.name]);
    final rest = items.length > 1
        ? items.skip(1).map((i) => i.name).join(', ')
        : items.isEmpty
        ? ''
        : sizeOrFolder(items.single);
    final icon = items.length == 1
        ? itemIcon(isDir: items.single.isDir, name: items.single.name)
        : Icons.folder_outlined;
    return Group(
      radius: 18,
      child: InkWell(
        onTap: items.isEmpty ? null : () => _showItems(context),
        child: Padding(
          padding: const EdgeInsets.all(14),
          child: Row(
            children: [
              _Stack(icon: icon, layers: items.length.clamp(1, 3)),
              const SizedBox(width: 14),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text.rich(
                      TextSpan(
                        text: first,
                        children: [
                          if (more != null)
                            TextSpan(
                              text: ' $more',
                              style: TextStyle(fontWeight: FontWeight.w400, color: p.ink2),
                            ),
                        ],
                      ),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600, color: p.ink),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      rest,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 13, color: p.ink2),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 8),
              _Chip(label: s.add, icon: Icons.add_rounded, onPressed: adding ? null : onAdd, busy: adding),
            ],
          ),
        ),
      ),
    );
  }

  void _showItems(BuildContext context) {
    showModalBottomSheet<void>(
      context: context,
      backgroundColor: Palette.of(context).ground,
      showDragHandle: true,
      isScrollControlled: true,
      builder: (c) => StatefulBuilder(
        builder: (c, setSheet) => SafeArea(
          child: ConstrainedBox(
            constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(c).height * 0.7),
            child: ListView(
              shrinkWrap: true,
              padding: const EdgeInsets.fromLTRB(20, 0, 20, 20),
              children: [
                SectionLabel(S.current.items.replaceAll('{n}', '${items.length}')),
                const SizedBox(height: 8),
                Rows(
                  children: [
                    for (final i in items)
                      ItemRow(
                        icon: itemIcon(isDir: i.isDir, name: i.name),
                        title: i.name,
                        subtitle: sizeOrFolder(i),
                        trailing: GhostIconButton(
                          icon: Icons.close_rounded,
                          tooltip: S.current.remove,
                          onPressed: () {
                            onRemove(i);
                            if (items.isEmpty) {
                              Navigator.pop(c);
                            } else {
                              setSheet(() {});
                            }
                          },
                        ),
                      ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// Up to three stacked tiles, the front one holding [icon].
class _Stack extends StatelessWidget {
  const _Stack({required this.icon, required this.layers});
  final IconData icon;
  final int layers;

  @override
  Widget build(BuildContext context) {
    final a = Palette.of(context).accent;
    return SizedBox(
      width: 48,
      height: 48,
      child: Stack(
        children: [
          if (layers > 2) _tile(left: 9, top: 0, color: a.withValues(alpha: 0.30)),
          if (layers > 1) _tile(left: 4, top: 3, color: a.withValues(alpha: 0.55)),
          Positioned(
            left: 0,
            top: 6,
            child: Container(
              width: 40,
              height: 42,
              decoration: BoxDecoration(color: a, borderRadius: BorderRadius.circular(9)),
              child: Icon(icon, size: 21, color: Colors.white),
            ),
          ),
        ],
      ),
    );
  }

  Widget _tile({required double left, required double top, required Color color}) => Positioned(
    left: left,
    top: top,
    child: Container(
      width: 38,
      height: 42,
      decoration: BoxDecoration(color: color, borderRadius: BorderRadius.circular(9)),
    ),
  );
}

class _Chip extends StatelessWidget {
  const _Chip({required this.label, required this.icon, required this.onPressed, this.busy = false});
  final String label;
  final IconData icon;
  final VoidCallback? onPressed;
  final bool busy;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Material(
      color: p.accent.withValues(alpha: Theme.of(context).brightness == Brightness.dark ? 0.18 : 0.10),
      shape: const StadiumBorder(),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: onPressed,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 11, vertical: 7),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              if (busy)
                SizedBox.square(
                  dimension: 14,
                  child: CircularProgressIndicator(strokeWidth: 2, color: p.link),
                )
              else
                Icon(icon, size: 15, color: p.link),
              const SizedBox(width: 4),
              Text(
                label,
                style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600, color: p.link),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// A row in an options group: a label on the left, a control on the right.
class OptionRow extends StatelessWidget {
  const OptionRow({super.key, required this.label, required this.child});
  final String label;
  final Widget child;

  @override
  Widget build(BuildContext context) => ConstrainedBox(
    constraints: const BoxConstraints(minHeight: 52),
    child: Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 6),
      child: Row(
        children: [
          Text(label, style: TextStyle(fontSize: 16, color: Palette.of(context).ink)),
          const SizedBox(width: 12),
          Expanded(
            child: Align(alignment: Alignment.centerRight, child: child),
          ),
        ],
      ),
    ),
  );
}

/// Three equal tinted buttons in a row (Paste / From file / My key).
class ButtonTriple extends StatelessWidget {
  const ButtonTriple({super.key, required this.buttons});
  final List<Pill> buttons;

  @override
  Widget build(BuildContext context) => Row(
    children: [
      for (final (i, b) in buttons.indexed) ...[if (i > 0) const SizedBox(width: 8), Expanded(child: b)],
    ],
  );
}
