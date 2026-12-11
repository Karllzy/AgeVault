import 'dart:convert';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:material_ui/material_ui.dart';

import 'src/rust/api/vault.dart';

/// A key pair made in AgeVault, saved on this device.
class SavedKey {
  SavedKey({
    required this.publicKey,
    required this.identity,
    required this.created,
    this.backedUp = false,
    this.shareWarned = false,
  });

  final String publicKey;

  /// The text of the identity file (`# created`, `# public key`, `AGE-SECRET-KEY-…`).
  final String identity;

  /// When it was made, in UTC.
  final DateTime created;

  /// Whether the private key has been exported since it was made.
  bool backedUp;

  /// Whether the "back up first" warning was shown when the public key went out.
  bool shareWarned;

  bool get postQuantum => publicKey.startsWith('age1pq1');

  Map<String, Object> toJson() => {
    'publicKey': publicKey,
    'identity': identity,
    'created': created.toIso8601String(),
    'backedUp': backedUp,
    'shareWarned': shareWarned,
  };

  factory SavedKey.fromJson(Map<String, Object?> j) => SavedKey(
    publicKey: j['publicKey']! as String,
    identity: j['identity']! as String,
    created: DateTime.parse(j['created']! as String),
    backedUp: j['backedUp'] as bool? ?? false,
    shareWarned: j['shareWarned'] as bool? ?? false,
  );
}

/// The key pairs made in AgeVault, newest or last used first: the first is the current key.
///
/// They are kept in the platform's secure storage (Android Keystore, iOS Keychain), on
/// this device only: never synced to iCloud, and left out of Android backups (see
/// `android/app/src/main/res/xml/data_extraction_rules.xml`). People who close the app
/// without exporting the private key would otherwise lose every file encrypted to it.
class Keyring {
  static const _storage = FlutterSecureStorage(
    // The default wipes everything it cannot read. With private keys in it, a read
    // error must never turn into lost keys.
    aOptions: AndroidOptions(resetOnError: false),
    iOptions: IOSOptions(accessibility: KeychainAccessibility.first_unlock_this_device),
  );
  static const _entry = 'keys.v1';

  static final keys = ValueNotifier<List<SavedKey>>(const []);

  /// Set when the saved keys could not be read. Nothing is written back then, so the
  /// stored keys are not overwritten by an empty list.
  static String? loadError;

  /// Set when the last change could not be saved.
  static final saveError = ValueNotifier<String?>(null);

  static SavedKey? get current => keys.value.firstOrNull;

  static Future<void> load() async {
    try {
      final text = await _storage.read(key: _entry);
      if (text == null) return;
      keys.value = [for (final j in jsonDecode(text) as List) SavedKey.fromJson((j as Map).cast())];
    } catch (e) {
      loadError = '$e';
    }
  }

  static Future<void> _save(List<SavedKey> list) async {
    keys.value = List.unmodifiable(list);
    if (loadError != null) {
      saveError.value = loadError;
      return;
    }
    try {
      await _storage.write(key: _entry, value: jsonEncode([for (final k in list) k.toJson()]));
      saveError.value = null;
    } catch (e) {
      saveError.value = '$e';
    }
  }

  /// Makes a key pair, saves it and makes it the current key.
  static Future<SavedKey> generate({required bool postQuantum}) async {
    final now = DateTime.now().toUtc();
    final stamp = '${now.toIso8601String().split('.').first}Z';
    final g = generateKey(postQuantum: postQuantum, created: stamp);
    final k = SavedKey(publicKey: g.publicKey, identity: g.identityFile, created: now);
    await _save([k, ...keys.value]);
    return k;
  }

  /// Makes [k] the current key.
  static Future<void> use(SavedKey k) => _save([k, ...keys.value.where((x) => x != k)]);

  static Future<void> delete(SavedKey k) => _save(keys.value.where((x) => x != k).toList());

  static Future<void> markBackedUp(SavedKey k) {
    k.backedUp = true;
    return _save(keys.value);
  }

  static Future<void> markShareWarned(SavedKey k) {
    k.shareWarned = true;
    return _save(keys.value);
  }

  /// The saved key with this public key, if any.
  static SavedKey? byPublic(String publicKey) =>
      keys.value.where((k) => k.publicKey == publicKey).firstOrNull;

  /// The saved keys among [publicKeys] whose private key is not backed up yet.
  static List<SavedKey> notBackedUp(Iterable<String> publicKeys) => [
    for (final p in publicKeys)
      if (byPublic(p) case final k? when !k.backedUp) k,
  ];
}
