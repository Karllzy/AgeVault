import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'files.dart';

/// State shared between the tabs, and what is remembered between runs.
///
/// Like the desktop app, AgeVault remembers which key mode each page used last and the
/// public keys that last worked. Passphrases and private keys are never saved.
class AppState {
  static late SharedPreferences _prefs;

  /// The selected tab: 0 encrypt, 1 decrypt, 2 keys.
  static final tab = ValueNotifier(0);

  static final recipients = TextEditingController();
  static final identity = TextEditingController();
  static final encryptByKey = ValueNotifier(false);
  static final decryptByKey = ValueNotifier(false);
  static final postQuantum = ValueNotifier(true);

  /// Files shared to AgeVault by other apps, waiting for the Encrypt or Decrypt page to
  /// take them into its list.
  static final toEncrypt = ValueNotifier<List<Picked>>(const []);
  static final toDecrypt = ValueNotifier<List<Picked>>(const []);

  static Future<void> init() async {
    _prefs = await SharedPreferences.getInstance();
    recipients.text = _prefs.getString('recipients') ?? '';
    encryptByKey.value = _prefs.getBool('encryptByKey') ?? false;
    decryptByKey.value = _prefs.getBool('decryptByKey') ?? false;
    postQuantum.value = _prefs.getBool('postQuantum') ?? true;
    encryptByKey.addListener(() => _prefs.setBool('encryptByKey', encryptByKey.value));
    decryptByKey.addListener(() => _prefs.setBool('decryptByKey', decryptByKey.value));
    postQuantum.addListener(() => _prefs.setBool('postQuantum', postQuantum.value));
  }

  /// Called after an encryption to public keys succeeded.
  static void rememberRecipients() => _prefs.setString('recipients', recipients.text.trim());
}
