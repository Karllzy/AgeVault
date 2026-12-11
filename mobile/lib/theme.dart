import 'package:material_ui/material_ui.dart';

/// The desktop app's palette (`src/ui.rs`): Apple-like neutrals with one blue accent.
class Palette extends ThemeExtension<Palette> {
  const Palette({
    required this.ground,
    required this.group,
    required this.hairline,
    required this.ink,
    required this.ink2,
    required this.ink3,
    required this.accent,
    required this.accentSoft,
    required this.fill,
    required this.success,
    required this.danger,
    required this.warning,
  });

  final Color ground, group, hairline, ink, ink2, ink3, accent, accentSoft, fill;
  final Color success, danger, warning;

  static const light = Palette(
    ground: Color(0xFFF5F5F7),
    group: Color(0xFFFFFFFF),
    hairline: Color(0xFFE5E5EA),
    ink: Color(0xFF1D1D1F),
    ink2: Color(0xFF6E6E73),
    ink3: Color(0xFF86868B),
    accent: Color(0xFF0071E3),
    accentSoft: Color(0x1A0071E3),
    fill: Color(0xFFE8E8ED),
    success: Color(0xFF1A7F37),
    danger: Color(0xFFC4291C),
    warning: Color(0xFFB25000),
  );

  static const dark = Palette(
    ground: Color(0xFF1C1C1E),
    group: Color(0xFF2C2C2E),
    hairline: Color(0xFF3A3A3C),
    ink: Color(0xFFF5F5F7),
    ink2: Color(0xFFA1A1A6),
    ink3: Color(0xFF8E8E93),
    accent: Color(0xFF0A84FF),
    accentSoft: Color(0x2E0A84FF),
    fill: Color(0xFF3A3A3C),
    success: Color(0xFF30D158),
    danger: Color(0xFFFF6961),
    warning: Color(0xFFFF9F0A),
  );

  static Palette of(BuildContext context) => Theme.of(context).extension<Palette>()!;

  @override
  Palette copyWith() => this;

  @override
  Palette lerp(Palette? other, double t) => t < 0.5 || other == null ? this : other;
}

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
    surfaceContainerHigh: p.fill,
    outline: p.ink3,
    outlineVariant: p.hairline,
    error: p.danger,
    secondaryContainer: p.accentSoft,
    onSecondaryContainer: p.accent,
  );
  final pill = const StadiumBorder();
  return ThemeData(
    colorScheme: scheme,
    scaffoldBackgroundColor: p.ground,
    extensions: [p],
    appBarTheme: AppBarTheme(
      backgroundColor: p.ground,
      surfaceTintColor: Colors.transparent,
      foregroundColor: p.ink,
      centerTitle: false,
      titleTextStyle: TextStyle(fontSize: 28, fontWeight: FontWeight.w700, color: p.ink),
    ),
    navigationBarTheme: NavigationBarThemeData(
      backgroundColor: p.group,
      indicatorColor: p.accentSoft,
      surfaceTintColor: Colors.transparent,
    ),
    cardTheme: CardThemeData(
      color: p.group,
      elevation: 0,
      margin: EdgeInsets.zero,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        shape: pill,
        minimumSize: const Size.fromHeight(50),
        textStyle: const TextStyle(fontSize: 17, fontWeight: FontWeight.w600),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(style: OutlinedButton.styleFrom(shape: pill)),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: p.fill,
      border: OutlineInputBorder(borderRadius: BorderRadius.circular(12), borderSide: BorderSide.none),
      contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 14),
    ),
    dividerTheme: DividerThemeData(color: p.hairline, space: 1, thickness: 1),
    snackBarTheme: const SnackBarThemeData(behavior: SnackBarBehavior.floating),
  );
}
