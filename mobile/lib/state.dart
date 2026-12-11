import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'files.dart';
import 'src/rust/api/vault.dart';
import 'strings.dart';

/// One finished encryption or decryption, kept for the Recent list while the app runs.
/// Its outputs stay in the workspace until the next start, so it can be reopened.
class Batch {
  Batch({
    required this.encrypt,
    required this.names,
    required this.results,
    this.recipients = 0,
    this.packedAs,
  }) : at = DateTime.now();

  final bool encrypt;
  final List<String> names;
  final List<ItemResult> results;

  /// How many public keys it was encrypted to; 0 for a passphrase.
  final int recipients;

  /// 'ZIP' or '7z' when the items were packed into one archive.
  final String? packedAs;
  final DateTime at;

  int get ok => results.where((r) => r.error == null).length;
}

/// State shared between the screens, and what is remembered between runs.
///
/// Like the desktop app, AgeVault remembers which key mode each page used last and the
/// public keys that last worked. Passphrases and private keys are never saved.
class AppState {
  static late SharedPreferences _prefs;

  /// The selected tab: 0 vault, 1 keys, 2 settings.
  static final tab = ValueNotifier(0);

  /// The public keys to encrypt to, one per entry.
  static final recipients = ValueNotifier<List<String>>(const []);

  /// Whether [recipients] are still the ones remembered from an earlier run.
  static bool recipientsRemembered = false;

  /// The private key (the text of an identity file) for this run only.
  static final identity = ValueNotifier<String?>(null);

  /// The key pair made on the Keys tab, kept for this run only.
  static final myKey = ValueNotifier<GeneratedKey?>(null);

  static final encryptByKey = ValueNotifier(false);
  static final decryptByKey = ValueNotifier(false);
  static final postQuantum = ValueNotifier(true);
  static final themeMode = ValueNotifier(ThemeMode.system);
  static final language = ValueNotifier('system');

  /// Finished batches, newest first.
  static final recent = ValueNotifier<List<Batch>>(const []);

  /// Files shared to AgeVault by other apps, waiting for a page to take them.
  static final toEncrypt = ValueNotifier<List<Picked>>(const []);
  static final toDecrypt = ValueNotifier<List<Picked>>(const []);

  static Future<void> init() async {
    _prefs = await SharedPreferences.getInstance();
    final saved = _prefs.getString('recipients') ?? '';
    recipients.value = [
      for (final l in saved.split('\n'))
        if (l.trim().isNotEmpty) l.trim(),
    ];
    recipientsRemembered = recipients.value.isNotEmpty;
    encryptByKey.value = _prefs.getBool('encryptByKey') ?? false;
    decryptByKey.value = _prefs.getBool('decryptByKey') ?? false;
    postQuantum.value = _prefs.getBool('postQuantum') ?? true;
    themeMode.value = ThemeMode.values.asNameMap()[_prefs.getString('theme')] ?? ThemeMode.system;
    language.value = _prefs.getString('language') ?? 'system';
    S.choice = language.value;

    encryptByKey.addListener(() => _prefs.setBool('encryptByKey', encryptByKey.value));
    decryptByKey.addListener(() => _prefs.setBool('decryptByKey', decryptByKey.value));
    postQuantum.addListener(() => _prefs.setBool('postQuantum', postQuantum.value));
    themeMode.addListener(() => _prefs.setString('theme', themeMode.value.name));
    language.addListener(() {
      S.choice = language.value;
      _prefs.setString('language', language.value);
    });
    recipients.addListener(() => recipientsRemembered = false);
  }

  /// Adds public keys that are not in the list yet. Returns how many were new.
  static int addRecipients(Iterable<String> keys) {
    final have = recipients.value.toSet();
    final add = [
      for (final k in keys)
        if (have.add(k)) k,
    ];
    if (add.isNotEmpty) recipients.value = [...recipients.value, ...add];
    return add.length;
  }

  /// Called after an encryption to public keys succeeded.
  static void rememberRecipients() => _prefs.setString('recipients', recipients.value.join('\n'));

  static void addRecent(Batch b) => recent.value = [b, ...recent.value];
}
