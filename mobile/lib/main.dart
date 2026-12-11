import 'dart:io';

import 'package:material_ui/material_ui.dart';
import 'package:agevault/src/rust/api/vault.dart';
import 'package:agevault/src/rust/frb_generated.dart';

Future<void> main() async {
  await RustLib.init();
  runApp(const AgeVaultApp());
}

/// Placeholder until the real screens land: runs a round trip through the Rust core
/// on the device and shows (and logs) the result.
class AgeVaultApp extends StatelessWidget {
  const AgeVaultApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'AgeVault',
      home: Scaffold(
        body: Center(
          child: FutureBuilder<String>(
            future: selfCheck(),
            builder: (context, snap) => Text(
              snap.data ?? (snap.hasError ? 'FAILED: ${snap.error}' : 'Checking…'),
              textAlign: TextAlign.center,
            ),
          ),
        ),
      ),
    );
  }
}

Future<String> selfCheck() async {
  final lines = <String>[];
  void check(bool ok, String what) {
    lines.add('${ok ? 'PASS' : 'FAIL'} $what');
    debugPrint('AGEVAULT_SELFCHECK ${ok ? 'PASS' : 'FAIL'} $what');
  }

  final pass = suggestPassphrase();
  check(pass.length == 23 && passphraseStrength(pass: pass) == 3, 'suggest $pass');

  final root = await Directory.systemTemp.createTemp('agevault');
  final src = File('${root.path}/note.txt')..writeAsStringSync('hello from the phone');
  final folder = Directory('${root.path}/Photos')..createSync();
  File('${folder.path}/a.txt').writeAsStringSync('A');
  final sealed = Directory('${root.path}/sealed')..createSync();
  final opened = Directory('${root.path}/opened')..createSync();

  final enc = await encrypt(
    job: Job(),
    inputs: [src.path, folder.path],
    with_: const EncryptWith.passphrase('correct horse'),
    format: FolderFormat.sevenZ,
    outputDir: sealed.path,
  );
  check(enc.every((r) => r.error == null), 'encrypt file + folder: ${enc.map((r) => r.output?.split('/').last ?? r.message).join(', ')}');

  final wrong = await decrypt(
    job: Job(),
    inputs: [enc.first.output!],
    with_: const DecryptWith.passphrase('wrong'),
    outputDir: opened.path,
  );
  check(wrong.single.error == ItemError.wrongKey, 'wrong passphrase rejected');

  final dec = await decrypt(
    job: Job(),
    inputs: enc.map((r) => r.output!).toList(),
    with_: const DecryptWith.passphrase('correct horse'),
    outputDir: opened.path,
  );
  check(File(dec[0].output!).readAsStringSync() == 'hello from the phone', 'file round trip');
  check(dec[1].isDir && File('${dec[1].output}/a.txt').readAsStringSync() == 'A', 'folder (7z) round trip');

  final key = generateKey(postQuantum: true, created: 'selfcheck');
  final sealedPk = await encrypt(
    job: Job(),
    inputs: [src.path],
    with_: EncryptWith.recipients(key.publicKey),
    format: FolderFormat.zip,
    outputDir: '${root.path}/pk',
  );
  final openedPk = await decrypt(
    job: Job(),
    inputs: [sealedPk.single.output!],
    with_: DecryptWith.identity(key.identityFile),
    outputDir: '${root.path}/pk-open',
  );
  check(File(openedPk.single.output!).readAsStringSync() == 'hello from the phone', 'post-quantum public key round trip');

  root.deleteSync(recursive: true);
  return lines.join('\n');
}
