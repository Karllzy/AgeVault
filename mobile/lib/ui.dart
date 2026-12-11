import 'package:material_ui/material_ui.dart';

import 'files.dart';
import 'src/rust/api/vault.dart';
import 'strings.dart';
import 'theme.dart';

/// The building blocks of the mobile design: grouped cards, pill buttons, iOS-style
/// segmented controls and switches, a navigation header and a large title.

void toast(BuildContext context, String message) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(message)));
}

/// A tab's large title, with an optional button on the right.
class LargeTitle extends StatelessWidget {
  const LargeTitle(this.title, {super.key, this.leading, this.trailing});
  final String title;
  final Widget? leading, trailing;

  @override
  Widget build(BuildContext context) {
    return Row(
      children: [
        if (leading != null) ...[leading!, const SizedBox(width: 10)],
        Expanded(
          child: Text(
            title,
            style: TextStyle(
              fontSize: 32,
              fontWeight: FontWeight.w700,
              letterSpacing: -0.5,
              color: Palette.of(context).ink,
            ),
          ),
        ),
        ?trailing,
      ],
    );
  }
}

/// A pushed page's bar: a back link on the left, the title in the middle.
class NavHeader extends StatelessWidget {
  const NavHeader({super.key, this.back, this.onBack, this.title, this.trailing});
  final String? back;
  final VoidCallback? onBack;
  final String? title;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return SizedBox(
      height: 52,
      child: Stack(
        alignment: Alignment.center,
        children: [
          if (title != null)
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 96),
              child: Text(
                title!,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(fontSize: 17, fontWeight: FontWeight.w600, color: p.ink),
              ),
            ),
          if (back != null)
            Align(
              alignment: Alignment.centerLeft,
              child: TextLink(
                onPressed: onBack ?? () => Navigator.maybePop(context),
                icon: Icons.chevron_left_rounded,
                label: back!,
                size: 17,
              ),
            ),
          if (trailing != null) Align(alignment: Alignment.centerRight, child: trailing),
        ],
      ),
    );
  }
}

/// Accent-coloured text that acts as a button.
class TextLink extends StatelessWidget {
  const TextLink({
    super.key,
    required this.label,
    required this.onPressed,
    this.icon,
    this.size = 15,
    this.weight = FontWeight.w400,
    this.color,
  });
  final String label;
  final VoidCallback? onPressed;
  final IconData? icon;
  final double size;
  final FontWeight weight;
  final Color? color;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    final c = onPressed == null ? p.ink3 : color ?? p.link;
    return Semantics(
      button: true,
      child: InkWell(
        onTap: onPressed,
        borderRadius: BorderRadius.circular(22),
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: 44),
          child: Padding(
            padding: EdgeInsets.symmetric(horizontal: icon == null ? 12 : 4),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                if (icon != null) Icon(icon, size: size + 9, color: c),
                Text(
                  label,
                  style: TextStyle(fontSize: size, fontWeight: weight, color: c),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

enum PillStyle { primary, secondary, tinted, warning, danger }

/// The design's rounded button.
class Pill extends StatelessWidget {
  const Pill({
    super.key,
    required this.label,
    required this.onPressed,
    this.icon,
    this.style = PillStyle.primary,
    this.height = 54,
    this.fontSize,
    this.busy = false,
  });
  final String label;
  final VoidCallback? onPressed;
  final IconData? icon;
  final PillStyle style;
  final double height;
  final double? fontSize;
  final bool busy;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    final enabled = onPressed != null && !busy;
    final (bg, fg) = switch (style) {
      PillStyle.primary => (p.accent, Colors.white),
      PillStyle.secondary => (p.fill, p.ink),
      PillStyle.tinted => (p.group, p.link),
      PillStyle.warning => (p.warning, p.onAlert),
      PillStyle.danger => (p.danger, p.onAlert),
    };
    final size =
        fontSize ??
        (height >= 54
            ? 17.0
            : height >= 48
            ? 15.0
            : 14.0);
    return Opacity(
      opacity: enabled || busy ? 1 : 0.45,
      child: Material(
        color: bg,
        shape: const StadiumBorder(),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: enabled ? onPressed : null,
          child: SizedBox(
            height: height,
            child: Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                if (busy)
                  SizedBox.square(
                    dimension: size,
                    child: CircularProgressIndicator(strokeWidth: 2, color: fg),
                  )
                else if (icon != null)
                  Icon(icon, size: size + 2, color: fg),
                if (busy || icon != null) SizedBox(width: height >= 48 ? 8 : 6),
                Flexible(
                  child: Text(
                    label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(fontSize: size, fontWeight: FontWeight.w600, color: fg),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// A white (dark: grey) rounded group.
class Group extends StatelessWidget {
  const Group({super.key, required this.child, this.padding = EdgeInsets.zero, this.radius = 16});
  final Widget child;
  final EdgeInsets padding;
  final double radius;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: padding,
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        color: Palette.of(context).group,
        borderRadius: BorderRadius.circular(radius),
      ),
      child: child,
    );
  }
}

/// Rows in a [Group], with hairlines between them that start after the leading icon.
class Rows extends StatelessWidget {
  const Rows({super.key, required this.children, this.indent = 64});
  final List<Widget> children;
  final double indent;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Group(
      child: Column(
        children: [
          for (final (i, c) in children.indexed) ...[
            if (i > 0)
              Padding(
                padding: EdgeInsets.only(left: indent),
                child: Container(height: 1, color: p.hairline),
              ),
            c,
          ],
        ],
      ),
    );
  }
}

/// A list row: icon tile, title and subtitle, and something on the right.
class ItemRow extends StatelessWidget {
  const ItemRow({
    super.key,
    required this.icon,
    required this.title,
    this.subtitle,
    this.trailing,
    this.onTap,
    this.tint,
    this.mono = false,
    this.subtitleColor,
  });
  final IconData icon;
  final String title;
  final String? subtitle;
  final Widget? trailing;
  final VoidCallback? onTap;
  final Color? tint;
  final bool mono;
  final Color? subtitleColor;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return InkWell(
      onTap: onTap,
      child: ConstrainedBox(
        constraints: const BoxConstraints(minHeight: 60),
        child: Padding(
          padding: const EdgeInsets.fromLTRB(14, 8, 6, 8),
          child: Row(
            children: [
              IconTile(icon: icon, color: tint ?? p.accent),
              const SizedBox(width: 14),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      title,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: mono ? 14 : 16,
                        fontFamily: mono ? _monoFace : null,
                        color: p.ink,
                      ),
                    ),
                    if (subtitle != null)
                      Padding(
                        padding: const EdgeInsets.only(top: 1),
                        child: Text(
                          subtitle!,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(fontSize: 13, color: subtitleColor ?? p.ink3),
                        ),
                      ),
                  ],
                ),
              ),
              if (trailing != null) trailing! else const SizedBox(width: 8),
            ],
          ),
        ),
      ),
    );
  }
}

const _monoFace = mono;

/// A small rounded square with a tinted icon.
class IconTile extends StatelessWidget {
  const IconTile({super.key, required this.icon, required this.color, this.size = 36});
  final IconData icon;
  final Color color;
  final double size;

  @override
  Widget build(BuildContext context) {
    final dark = Theme.of(context).brightness == Brightness.dark;
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: color.withValues(alpha: dark ? 0.18 : 0.10),
        borderRadius: BorderRadius.circular(size * 0.28),
      ),
      child: Icon(icon, size: size * 0.53, color: color),
    );
  }
}

/// A grey caption above a group.
class SectionLabel extends StatelessWidget {
  const SectionLabel(this.text, {super.key, this.trailing, this.upper = false});
  final String text;
  final Widget? trailing;
  final bool upper;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.center,
        children: [
          Expanded(
            child: Text(
              upper ? text.toUpperCase() : text,
              style: TextStyle(
                fontSize: 13,
                fontWeight: FontWeight.w600,
                color: p.ink2,
                letterSpacing: upper ? 0.4 : 0,
              ),
            ),
          ),
          ?trailing,
        ],
      ),
    );
  }
}

/// Small grey explanatory text.
class Hint extends StatelessWidget {
  const Hint(this.text, {super.key, this.center = false, this.color});
  final String text;
  final bool center;
  final Color? color;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(horizontal: 4),
    child: Text(
      text,
      textAlign: center ? TextAlign.center : TextAlign.start,
      style: TextStyle(fontSize: 13, height: 1.4, color: color ?? Palette.of(context).ink3),
    ),
  );
}

/// One choice of a [Segmented] control.
class Segment<T> {
  const Segment(this.value, this.label, [this.icon]);
  final T value;
  final String label;
  final IconData? icon;
}

/// The iOS segmented control: a grey track with a raised thumb on the chosen segment.
class Segmented<T> extends StatelessWidget {
  const Segmented({
    super.key,
    required this.segments,
    required this.value,
    required this.onChanged,
    this.small = false,
    this.label,
  });
  final List<Segment<T>> segments;
  final T value;
  final ValueChanged<T> onChanged;
  final bool small;
  final String? label;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    final dark = Theme.of(context).brightness == Brightness.dark;
    return Semantics(
      label: label,
      child: Container(
        height: small ? 32 : 40,
        padding: EdgeInsets.all(small ? 2 : 3),
        decoration: BoxDecoration(color: p.track, borderRadius: BorderRadius.circular(small ? 9 : 11)),
        child: Row(
          mainAxisSize: small ? MainAxisSize.min : MainAxisSize.max,
          children: [
            for (final s in segments)
              _wrap(
                Semantics(
                  selected: s.value == value,
                  button: true,
                  child: GestureDetector(
                    behavior: HitTestBehavior.opaque,
                    onTap: () => onChanged(s.value),
                    child: AnimatedContainer(
                      duration: const Duration(milliseconds: 180),
                      padding: EdgeInsets.symmetric(horizontal: small ? 14 : 8),
                      decoration: BoxDecoration(
                        color: s.value == value ? p.thumb : Colors.transparent,
                        borderRadius: BorderRadius.circular(small ? 7 : 8),
                        boxShadow: s.value == value && !dark
                            ? const [BoxShadow(color: Color(0x1A000000), blurRadius: 2, offset: Offset(0, 1))]
                            : null,
                      ),
                      alignment: Alignment.center,
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          if (s.icon != null) ...[
                            Icon(s.icon, size: 17, color: s.value == value ? p.ink : p.ink2),
                            const SizedBox(width: 7),
                          ],
                          Flexible(
                            child: Text(
                              s.label,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                fontSize: small ? 13 : 14,
                                fontWeight: s.value == value ? FontWeight.w600 : FontWeight.w500,
                                color: s.value == value ? p.ink : p.ink2,
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }

  Widget _wrap(Widget w) => small ? w : Expanded(child: w);
}

/// The iOS switch: green when on.
class IosSwitch extends StatelessWidget {
  const IosSwitch({super.key, required this.value, required this.onChanged, this.label});
  final bool value;
  final ValueChanged<bool> onChanged;
  final String? label;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Semantics(
      toggled: value,
      label: label,
      child: GestureDetector(
        onTap: () => onChanged(!value),
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 180),
          width: 51,
          height: 31,
          padding: const EdgeInsets.all(2),
          decoration: BoxDecoration(
            color: value ? p.switchOn : p.fill,
            borderRadius: BorderRadius.circular(16),
          ),
          child: AnimatedAlign(
            duration: const Duration(milliseconds: 180),
            alignment: value ? Alignment.centerRight : Alignment.centerLeft,
            child: Container(
              width: 27,
              height: 27,
              decoration: const BoxDecoration(
                color: Colors.white,
                shape: BoxShape.circle,
                boxShadow: [BoxShadow(color: Color(0x26000000), blurRadius: 3, offset: Offset(0, 2))],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// A white rounded box holding a borderless text field, ringed in the accent colour
/// while it has focus.
class InputBox extends StatefulWidget {
  const InputBox({
    super.key,
    required this.controller,
    this.hint,
    this.obscure = false,
    this.mono = false,
    this.trailing,
    this.onSubmitted,
    this.action,
    this.focusNode,
    this.label,
  });
  final TextEditingController controller;
  final String? hint;
  final bool obscure, mono;
  final Widget? trailing;
  final VoidCallback? onSubmitted;
  final TextInputAction? action;
  final FocusNode? focusNode;
  final String? label;

  @override
  State<InputBox> createState() => _InputBoxState();
}

class _InputBoxState extends State<InputBox> {
  late final FocusNode _focus = widget.focusNode ?? FocusNode();

  @override
  void initState() {
    super.initState();
    _focus.addListener(_changed);
  }

  @override
  void dispose() {
    _focus.removeListener(_changed);
    if (widget.focusNode == null) _focus.dispose();
    super.dispose();
  }

  void _changed() => setState(() {});

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return AnimatedContainer(
      duration: const Duration(milliseconds: 120),
      height: 52,
      padding: EdgeInsets.only(left: 16, right: widget.trailing == null ? 16 : 4),
      decoration: BoxDecoration(
        color: p.group,
        borderRadius: BorderRadius.circular(14),
        border: Border.all(color: _focus.hasFocus ? p.accent : Colors.transparent, width: 2),
      ),
      child: Row(
        children: [
          Expanded(
            child: TextField(
              controller: widget.controller,
              focusNode: _focus,
              obscureText: widget.obscure,
              autocorrect: false,
              enableSuggestions: false,
              keyboardType: widget.obscure ? null : TextInputType.visiblePassword,
              textInputAction: widget.action,
              onSubmitted: (_) => widget.onSubmitted?.call(),
              style: TextStyle(
                fontSize: widget.mono ? 15 : 17,
                color: p.ink,
                fontFamily: widget.mono ? mono : null,
                letterSpacing: 0,
              ),
              decoration: InputDecoration.collapsed(
                hintText: widget.hint,
                hintStyle: TextStyle(color: p.ink3, fontSize: 17),
              ).copyWith(semanticCounterText: widget.label),
            ),
          ),
          ?widget.trailing,
        ],
      ),
    );
  }
}

/// Four bars and a word for how strong a passphrase is.
class StrengthMeter extends StatelessWidget {
  const StrengthMeter({super.key, required this.strength});
  final int? strength;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    final colors = [p.danger, p.warning, p.accent, p.success];
    final st = strength;
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 4),
      child: Row(
        children: [
          for (var i = 0; i < 4; i++) ...[
            if (i > 0) const SizedBox(width: 5),
            Expanded(
              child: AnimatedContainer(
                duration: const Duration(milliseconds: 150),
                height: 5,
                decoration: BoxDecoration(
                  color: st != null && i <= st ? colors[st] : p.fill,
                  borderRadius: BorderRadius.circular(3),
                ),
              ),
            ),
          ],
          const SizedBox(width: 10),
          SizedBox(
            width: 56,
            child: Text(
              st == null ? '' : S.current.strength[st],
              textAlign: TextAlign.end,
              style: TextStyle(
                fontSize: 13,
                fontWeight: FontWeight.w600,
                color: st == null ? p.ink3 : colors[st],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// The app's mark: a dark tile with a lock.
class AppMark extends StatelessWidget {
  const AppMark({super.key, this.size = 34});
  final double size;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    final dark = Theme.of(context).brightness == Brightness.dark;
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: dark ? p.ink : const Color(0xFF1D1D1F),
        borderRadius: BorderRadius.circular(size * 0.26),
      ),
      child: Icon(Icons.lock_rounded, size: size * 0.6, color: dark ? p.ground : const Color(0xFFF5F5F7)),
    );
  }
}

/// A round, filled icon button (44 px).
class RoundIconButton extends StatelessWidget {
  const RoundIconButton({super.key, required this.icon, required this.onPressed, required this.tooltip});
  final IconData icon;
  final VoidCallback? onPressed;
  final String tooltip;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Tooltip(
      message: tooltip,
      child: Material(
        color: p.fill,
        shape: const CircleBorder(),
        clipBehavior: Clip.antiAlias,
        child: InkWell(
          onTap: onPressed,
          child: SizedBox.square(dimension: 44, child: Icon(icon, size: 21, color: p.ink)),
        ),
      ),
    );
  }
}

/// A plain icon button with a 44 px target.
class GhostIconButton extends StatelessWidget {
  const GhostIconButton({
    super.key,
    required this.icon,
    required this.onPressed,
    required this.tooltip,
    this.color,
  });
  final IconData icon;
  final VoidCallback? onPressed;
  final String tooltip;
  final Color? color;

  @override
  Widget build(BuildContext context) => IconButton(
    tooltip: tooltip,
    onPressed: onPressed,
    icon: Icon(icon, size: 20, color: color ?? Palette.of(context).ink3),
    constraints: const BoxConstraints.tightFor(width: 44, height: 44),
    padding: EdgeInsets.zero,
  );
}

/// A large round badge with an icon, for the results page and dialogs.
class RoundBadge extends StatelessWidget {
  const RoundBadge({super.key, required this.icon, required this.color, this.size = 92});
  final IconData icon;
  final Color color;
  final double size;

  @override
  Widget build(BuildContext context) => Container(
    width: size,
    height: size,
    decoration: BoxDecoration(color: color.withValues(alpha: 0.12), shape: BoxShape.circle),
    child: Icon(icon, size: size * 0.56, color: color),
  );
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

/// A long key with its middle left out: `age1pq1j7nrfmh…kn3u3l`.
String shortKey(String key, {int head = 14, int tail = 6}) =>
    key.length <= head + tail + 1 ? key : '${key.substring(0, head)}…${key.substring(key.length - tail)}';

String keyKindLabel(KeyKind kind) => switch (kind) {
  KeyKind.postQuantum => S.current.kindPq,
  KeyKind.x25519 => S.current.kindX25519,
  KeyKind.ssh => S.current.kindSsh,
};

/// `notes.txt and 2 more`, split into the name and the rest.
(String, String?) namesTitle(List<String> names) => names.length <= 1
    ? (names.firstOrNull ?? '', null)
    : (names.first, S.current.andMore.replaceAll('{n}', '${names.length - 1}'));

/// The item's icon: a folder, or a file (locked when it is a `.age` file).
IconData itemIcon({required bool isDir, required String name}) => isDir
    ? Icons.folder_outlined
    : name.toLowerCase().endsWith('.age')
    ? Icons.lock_outline_rounded
    : Icons.description_outlined;

String clock(DateTime t) => '${t.hour.toString().padLeft(2, '0')}:${t.minute.toString().padLeft(2, '0')}';

String sizeOrFolder(Picked p) => p.isDir
    ? '${S.current.folderMeta.replaceAll('{n}', '${p.files}')} · ${formatSize(p.size)}'
    : formatSize(p.size);

/// A small coloured label, such as "In use" or "Not backed up".
class Tag extends StatelessWidget {
  const Tag(this.text, {super.key, required this.color});
  final String text;
  final Color color;

  @override
  Widget build(BuildContext context) => Container(
    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
    decoration: BoxDecoration(color: color.withValues(alpha: 0.16), borderRadius: BorderRadius.circular(10)),
    child: Text(
      text,
      style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: color),
    ),
  );
}

/// A bottom sheet with a badge, a title, a message and two buttons, like the private-key
/// warning in the design. Gives true for [ok], false for [no] and null when dismissed.
Future<bool?> askSheet(
  BuildContext context, {
  required IconData icon,
  required Color color,
  required String title,
  required String body,
  required String ok,
  required String no,
  PillStyle okStyle = PillStyle.primary,
}) {
  final p = Palette.of(context);
  return showModalBottomSheet<bool>(
    context: context,
    backgroundColor: p.group,
    showDragHandle: true,
    isScrollControlled: true,
    shape: const RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(28))),
    builder: (c) => SafeArea(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(24, 0, 24, 16),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            RoundBadge(icon: icon, color: color, size: 68),
            const SizedBox(height: 14),
            Text(
              title,
              textAlign: TextAlign.center,
              style: TextStyle(fontSize: 20, fontWeight: FontWeight.w700, color: p.ink),
            ),
            const SizedBox(height: 10),
            Text(
              body,
              textAlign: TextAlign.center,
              style: TextStyle(fontSize: 15, height: 1.47, color: p.ink2),
            ),
            const SizedBox(height: 22),
            Pill(label: ok, style: okStyle, onPressed: () => Navigator.pop(c, true)),
            const SizedBox(height: 10),
            Pill(label: no, style: PillStyle.secondary, onPressed: () => Navigator.pop(c, false)),
          ],
        ),
      ),
    ),
  );
}
