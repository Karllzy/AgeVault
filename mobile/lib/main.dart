import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'files.dart';
import 'inbox.dart';
import 'keyring.dart';
import 'screens/keys_screen.dart';
import 'screens/settings_screen.dart';
import 'screens/vault_screen.dart';
import 'src/rust/frb_generated.dart';
import 'state.dart';
import 'strings.dart';
import 'theme.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
  await Future.wait([Workspace.init(), AppState.init(), Keyring.load()]);
  runApp(const AgeVaultApp());
  Inbox.init();
}

/// Opens pages for shared files from outside the widget tree.
final navigator = GlobalKey<NavigatorState>();

class AgeVaultApp extends StatelessWidget {
  const AgeVaultApp({super.key});

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge([AppState.themeMode, AppState.language]),
      builder: (context, _) => MaterialApp(
        title: S.current.appName,
        debugShowCheckedModeBanner: false,
        navigatorKey: navigator,
        scaffoldMessengerKey: messenger,
        theme: buildTheme(Brightness.light),
        darkTheme: buildTheme(Brightness.dark),
        themeMode: AppState.themeMode.value,
        // A new language rebuilds every screen, which read their text when they build.
        home: Home(key: ValueKey(AppState.language.value)),
      ),
    );
  }
}

class Home extends StatefulWidget {
  const Home({super.key});

  @override
  State<Home> createState() => _HomeState();
}

class _HomeState extends State<Home> {
  @override
  void initState() {
    super.initState();
    AppState.toEncrypt.addListener(_shared);
    AppState.toDecrypt.addListener(_shared);
    scheduleMicrotask(_shared);
  }

  @override
  void dispose() {
    AppState.toEncrypt.removeListener(_shared);
    AppState.toDecrypt.removeListener(_shared);
    super.dispose();
  }

  /// Opens a page for files shared to AgeVault, unless an open page took them already.
  void _shared() => scheduleMicrotask(() {
    for (final (inbox, decrypt) in [(AppState.toEncrypt, false), (AppState.toDecrypt, true)]) {
      final items = inbox.value;
      final ctx = navigator.currentContext;
      if (items.isEmpty || ctx == null) continue;
      inbox.value = const [];
      AppState.tab.value = 0;
      openItems(ctx, items, decrypt: decrypt);
    }
  });

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    return ValueListenableBuilder(
      valueListenable: AppState.tab,
      builder: (context, tab, _) => Scaffold(
        body: IndexedStack(index: tab, children: const [VaultScreen(), KeysScreen(), SettingsScreen()]),
        bottomNavigationBar: _TabBar(
          index: tab,
          onTap: (i) {
            FocusScope.of(context).unfocus();
            AppState.tab.value = i;
          },
          items: [
            (Icons.lock_outline_rounded, s.tabVault),
            (Icons.key_rounded, s.tabKeys),
            (Icons.tune_rounded, s.tabSettings),
          ],
        ),
      ),
    );
  }
}

/// The design's tab bar: translucent, a hairline on top, the chosen tab in the accent.
class _TabBar extends StatelessWidget {
  const _TabBar({required this.index, required this.onTap, required this.items});
  final int index;
  final ValueChanged<int> onTap;
  final List<(IconData, String)> items;

  @override
  Widget build(BuildContext context) {
    final p = Palette.of(context);
    return Container(
      decoration: BoxDecoration(
        color: p.bar,
        border: Border(top: BorderSide(color: p.hairline)),
      ),
      child: SafeArea(
        top: false,
        child: SizedBox(
          height: 58,
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceAround,
            children: [
              for (final (i, (icon, label)) in items.indexed)
                Semantics(
                  selected: i == index,
                  button: true,
                  child: InkWell(
                    onTap: () => onTap(i),
                    borderRadius: BorderRadius.circular(12),
                    child: SizedBox(
                      width: 96,
                      child: Column(
                        mainAxisAlignment: MainAxisAlignment.center,
                        children: [
                          Icon(icon, size: 26, color: i == index ? p.link : p.ink2),
                          const SizedBox(height: 3),
                          Text(
                            label,
                            style: TextStyle(
                              fontSize: 11,
                              fontWeight: i == index ? FontWeight.w600 : FontWeight.w500,
                              color: i == index ? p.link : p.ink2,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}
