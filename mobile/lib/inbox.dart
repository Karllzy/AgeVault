import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'files.dart';
import 'src/rust/api/vault.dart';
import 'state.dart';
import 'strings.dart';

/// Shows messages from outside any page, such as about a share that just arrived.
final messenger = GlobalKey<ScaffoldMessengerState>();

/// Takes in what other apps share to AgeVault or open with it (Android).
///
/// `.age` files go to the Decrypt page, other files to the Encrypt page, and shared text
/// is read as public keys to encrypt to.
class Inbox {
  static const _channel = MethodChannel('agevault/share');

  /// Takes whatever started the app, then listens for shares while it runs.
  static void init() {
    _channel.setMethodCallHandler((call) async {
      if (call.method == 'incoming') await _take();
    });
    _take();
  }

  static Future<void> _take() async {
    final Map<Object?, Object?>? got;
    try {
      got = await _channel.invokeMapMethod('take', {'dir': Workspace.path});
    } on MissingPluginException {
      return; // Not on Android.
    }
    if (got == null) return;
    final s = S.current;

    final files = [
      for (final f in (got['files'] as List? ?? const []).cast<Map>())
        Picked(f['name'] as String, f['path'] as String, (f['size'] as num).toInt()),
    ];
    final age = [
      for (final f in files)
        if (f.name.toLowerCase().endsWith('.age')) f,
    ];
    final plain = [
      for (final f in files)
        if (!age.contains(f)) f,
    ];
    if (plain.isNotEmpty) {
      AppState.toEncrypt.value = [...AppState.toEncrypt.value, ...plain];
      AppState.tab.value = 0;
    }
    if (age.isNotEmpty) {
      AppState.toDecrypt.value = [...AppState.toDecrypt.value, ...age];
      AppState.tab.value = 1;
    }

    final failed = (got['failed'] as num?)?.toInt() ?? 0;
    if (failed > 0) _say(s.sharedFailed.replaceAll('{n}', '$failed'));

    final text = got['text'] as String?;
    if (text != null) _addKeys(text);
  }

  static void _addKeys(String text) {
    final s = S.current;
    List<String> keys;
    try {
      keys = [for (final r in checkRecipients(text: text)) r.key];
    } catch (_) {
      keys = const [];
    }
    if (keys.isEmpty) return _say(s.sharedNotKey);
    final cur = AppState.recipients.text.trim();
    final have = cur.split(RegExp(r'\s+')).toSet();
    final add = [
      for (final k in keys)
        if (!have.contains(k)) k,
    ];
    if (add.isNotEmpty) AppState.recipients.text = [if (cur.isNotEmpty) cur, ...add].join('\n');
    AppState.encryptByKey.value = true;
    AppState.tab.value = 0;
    _say(s.sharedKeys.replaceAll('{n}', '${keys.length}'));
  }

  static void _say(String message) => messenger.currentState
    ?..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(message)));
}
