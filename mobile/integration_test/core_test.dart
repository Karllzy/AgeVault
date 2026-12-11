import 'dart:io';

import 'package:agevault/src/rust/api/vault.dart';
import 'package:agevault/src/rust/frb_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() async => await RustLib.init());

  test('passphrase helpers', () {
    final pass = suggestPassphrase();
    expect(pass.length, 23);
    expect(passphraseStrength(pass: pass), 3);
    expect(passphraseStrength(pass: ''), isNull);
  });

  test('encrypt and decrypt a file on the device', () async {
    final root = await Directory.systemTemp.createTemp('agevault');
    final src = File('${root.path}/note.txt')..writeAsStringSync('hello from the phone');
    final sealed = Directory('${root.path}/sealed')..createSync();
    final opened = Directory('${root.path}/opened')..createSync();

    final enc = await encrypt(
      job: Job(),
      inputs: [src.path],
      with_: const EncryptWith.passphrase('correct horse'),
      format: FolderFormat.zip,
      outputDir: sealed.path,
    );
    expect(enc.single.error, isNull, reason: enc.single.message);
    expect(enc.single.output, endsWith('note.txt.age'));

    final wrong = await decrypt(
      job: Job(),
      inputs: [enc.single.output!],
      with_: const DecryptWith.passphrase('wrong'),
      outputDir: opened.path,
    );
    expect(wrong.single.error, ItemError.wrongKey);

    final dec = await decrypt(
      job: Job(),
      inputs: [enc.single.output!],
      with_: const DecryptWith.passphrase('correct horse'),
      outputDir: opened.path,
    );
    expect(dec.single.error, isNull, reason: dec.single.message);
    expect(File(dec.single.output!).readAsStringSync(), 'hello from the phone');
    root.deleteSync(recursive: true);
  });

  test('public key round trip', () async {
    final key = generateKey(postQuantum: true, created: 'test');
    expect(checkRecipients(text: key.publicKey).single.kind, KeyKind.postQuantum);
  });
}
