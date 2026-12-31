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

  for (final format in [FolderFormat.zip, FolderFormat.sevenZ]) {
    test('${format.name} restores file times and empty entries', () async {
      final root = await Directory.systemTemp.createTemp('agevault-archive-');
      addTearDown(() => root.deleteSync(recursive: true));
      final source = Directory('${root.path}/photos')..createSync();
      final nested = Directory('${source.path}/nested')..createSync();
      Directory('${source.path}/empty-dir').createSync();
      final note = File('${nested.path}/note.txt')..writeAsStringSync('mobile');
      final empty = File('${source.path}/empty.txt')..createSync();
      // Odd seconds detect a lost extended ZIP timestamp (DOS rounds to 2 s).
      final modified = DateTime.utc(2024, 6, 15, 7, 8, 9);
      note.setLastModifiedSync(modified);
      empty.setLastModifiedSync(modified);
      final sealed = Directory('${root.path}/sealed')..createSync();
      final opened = Directory('${root.path}/opened')..createSync();
      final key = generateKey(postQuantum: false, created: 'test');
      final enc = (await encrypt(
        job: Job(),
        inputs: [source.path],
        with_: EncryptWith.recipients(key.publicKey),
        format: format,
        outputDir: sealed.path,
      )).single;
      expect(enc.error, isNull, reason: enc.message);
      final ext = format == FolderFormat.zip ? 'zip' : '7z';
      expect(enc.output, endsWith('photos.$ext.age'));

      final dec = (await decrypt(
        job: Job(),
        inputs: [enc.output!],
        with_: DecryptWith.identity(key.identityFile),
        outputDir: opened.path,
      )).single;
      expect(dec.error, isNull, reason: dec.message);
      expect(dec.isDir, isTrue);
      expect(dec.output, '${opened.path}/photos');
      final restored = File('${dec.output}/nested/note.txt');
      final restoredEmpty = File('${dec.output}/empty.txt');
      expect(restored.readAsStringSync(), 'mobile');
      expect(restoredEmpty.lengthSync(), 0);
      expect(Directory('${dec.output}/empty-dir').listSync(), isEmpty);
      for (final file in [restored, restoredEmpty]) {
        expect(file.lastModifiedSync().toUtc(), modified);
      }
    });
  }
}
