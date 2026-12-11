import 'package:material_ui/material_ui.dart';

import 'files.dart';
import 'inbox.dart';
import 'screens/decrypt_screen.dart';
import 'screens/encrypt_screen.dart';
import 'screens/keys_screen.dart';
import 'src/rust/frb_generated.dart';
import 'state.dart';
import 'strings.dart';
import 'theme.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
  await Future.wait([Workspace.init(), AppState.init()]);
  runApp(const AgeVaultApp());
  Inbox.init();
}

class AgeVaultApp extends StatelessWidget {
  const AgeVaultApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: S.current.appName,
      scaffoldMessengerKey: messenger,
      debugShowCheckedModeBanner: false,
      theme: buildTheme(Brightness.light),
      darkTheme: buildTheme(Brightness.dark),
      home: const Home(),
    );
  }
}

class Home extends StatelessWidget {
  const Home({super.key});

  @override
  Widget build(BuildContext context) {
    final s = S.current;
    return ValueListenableBuilder(
      valueListenable: AppState.tab,
      builder: (context, tab, _) => Scaffold(
        body: IndexedStack(index: tab, children: const [EncryptScreen(), DecryptScreen(), KeysScreen()]),
        bottomNavigationBar: NavigationBar(
          selectedIndex: tab,
          onDestinationSelected: (i) {
            FocusScope.of(context).unfocus();
            AppState.tab.value = i;
          },
          destinations: [
            NavigationDestination(
              icon: const Icon(Icons.lock_outline),
              selectedIcon: const Icon(Icons.lock),
              label: s.tabEncrypt,
            ),
            NavigationDestination(
              icon: const Icon(Icons.lock_open_outlined),
              selectedIcon: const Icon(Icons.lock_open),
              label: s.tabDecrypt,
            ),
            NavigationDestination(
              icon: const Icon(Icons.key_outlined),
              selectedIcon: const Icon(Icons.key),
              label: s.tabKeys,
            ),
          ],
        ),
      ),
    );
  }
}
