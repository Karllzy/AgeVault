import 'package:material_ui/material_ui.dart';

/// The colours of the mobile design (the "AgeVault mobile design" canvas), which follow
/// the desktop app's palette: Apple-like neutrals with one blue accent.
class Palette extends ThemeExtension<Palette> {
  const Palette({
    required this.ground,
    required this.group,
    required this.hairline,
    required this.ink,
    required this.ink2,
    required this.ink3,
    required this.accent,
    required this.link,
    required this.accentSoft,
    required this.fill,
    required this.track,
    required this.thumb,
    required this.bar,
    required this.success,
    required this.switchOn,
    required this.danger,
    required this.warning,
  });

  /// [ground] is the page, [group] a card or field on it, [fill] a secondary button.
  final Color ground, group, hairline, fill;

  /// Text: primary, secondary, tertiary.
  final Color ink, ink2, ink3;

  /// [accent] fills buttons; [link] is accent-coloured text, lighter in dark mode.
  final Color accent, link, accentSoft;

  /// A segmented control's track and selected thumb.
  final Color track, thumb;

  /// The tab bar.
  final Color bar;
  final Color success, switchOn, danger, warning;

  /// Text on a [warning] or [danger] fill.
  Color get onAlert => ground == const Color(0xFF1C1C1E) ? ground : const Color(0xFFFFFFFF);

  static const light = Palette(
    ground: Color(0xFFF5F5F7),
    group: Color(0xFFFFFFFF),
    hairline: Color(0xFFE5E5EA),
    fill: Color(0xFFE8E8ED),
    ink: Color(0xFF1D1D1F),
    ink2: Color(0xFF6E6E73),
    ink3: Color(0xFF86868B),
    accent: Color(0xFF0071E3),
    link: Color(0xFF0071E3),
    accentSoft: Color(0x1A0071E3),
    track: Color(0xFFE8E8ED),
    thumb: Color(0xFFFFFFFF),
    bar: Color(0xF0FAFAFC),
    success: Color(0xFF1A7F37),
    switchOn: Color(0xFF34C759),
    danger: Color(0xFFC4291C),
    warning: Color(0xFFB25000),
  );

  static const dark = Palette(
    ground: Color(0xFF1C1C1E),
    group: Color(0xFF2C2C2E),
    hairline: Color(0xFF3A3A3C),
    fill: Color(0xFF3A3A3C),
    ink: Color(0xFFF5F5F7),
    ink2: Color(0xFFA1A1A6),
    ink3: Color(0xFF8E8E93),
    accent: Color(0xFF0A84FF),
    link: Color(0xFF4DA3FF),
    accentSoft: Color(0x2E0A84FF),
    track: Color(0xFF2C2C2E),
    thumb: Color(0xFF636366),
    bar: Color(0xF01C1C1E),
    success: Color(0xFF30D158),
    switchOn: Color(0xFF30D158),
    danger: Color(0xFFFF6961),
    warning: Color(0xFFFF9F0A),
  );

  static Palette of(BuildContext context) => Theme.of(context).extension<Palette>()!;

  @override
  Palette copyWith() => this;

  @override
  Palette lerp(Palette? other, double t) => t < 0.5 || other == null ? this : other;
}

/// The monospace face for keys and passphrases.
const mono = 'monospace';

ThemeData buildTheme(Brightness brightness) {
  final p = brightness == Brightness.dark ? Palette.dark : Palette.light;
  final scheme = ColorScheme.fromSeed(seedColor: p.accent, brightness: brightness).copyWith(
    primary: p.accent,
    onPrimary: Colors.white,
    surface: p.ground,
    onSurface: p.ink,
    onSurfaceVariant: p.ink2,
    surfaceContainerLowest: p.group,
    surfaceContainerLow: p.group,
    surfaceContainer: p.group,
    surfaceContainerHigh: p.group,
    surfaceContainerHighest: p.fill,
    outline: p.ink3,
    outlineVariant: p.hairline,
    error: p.danger,
  );
  return ThemeData(
    colorScheme: scheme,
    scaffoldBackgroundColor: p.ground,
    extensions: [p],
    splashFactory: NoSplash.splashFactory,
    textSelectionTheme: TextSelectionThemeData(
      cursorColor: p.accent,
      selectionColor: p.accent.withValues(alpha: 0.3),
      selectionHandleColor: p.accent,
    ),
    snackBarTheme: SnackBarThemeData(
      behavior: SnackBarBehavior.floating,
      backgroundColor: brightness == Brightness.dark ? const Color(0xFF3A3A3C) : const Color(0xFF1D1D1F),
      contentTextStyle: const TextStyle(color: Colors.white, fontSize: 15),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
    ),
    dialogTheme: DialogThemeData(backgroundColor: p.group),
    progressIndicatorTheme: ProgressIndicatorThemeData(color: p.accent, linearTrackColor: p.fill),
  );
}
