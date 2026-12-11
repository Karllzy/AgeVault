import 'dart:convert';
import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:path_provider/path_provider.dart';
import 'package:share_plus/share_plus.dart';

/// The app works on local copies: on Android the picker hands out `content://` URIs that
/// the Rust core cannot open, so every picked file is copied into the app's cache first.
/// Results are written there too, and leave the app through Share or Save.
class Workspace {
  static late Directory _root;

  /// Starts from an empty workspace: nothing from an earlier run (plaintext included)
  /// is left lying around in the cache.
  static Future<void> init() async {
    _root = Directory('${(await getTemporaryDirectory()).path}/agevault');
    if (_root.existsSync()) _root.deleteSync(recursive: true);
    _root.createSync(recursive: true);
    FilePicker.clearTemporaryFiles().ignore();
  }

  static String get path => _root.path;

  static int _n = 0;

  /// A new, empty directory.
  static Directory fresh(String kind) =>
      Directory('${_root.path}/$kind-${DateTime.now().millisecondsSinceEpoch}-${_n++}')
        ..createSync(recursive: true);
}

/// A picked file, copied into the workspace.
class Picked {
  Picked(this.name, this.path, this.size);
  final String name;
  final String path;
  final int size;

  void delete() {
    try {
      File(path).parent.deleteSync(recursive: true);
    } catch (_) {}
  }
}

/// Lets the user pick files and copies each into its own workspace directory, so that two
/// files with the same name never collide. Returns an empty list when cancelled.
Future<List<Picked>> pickFiles() async {
  final files = await FilePicker.pickFiles();
  final out = <Picked>[];
  for (final f in files) {
    final dir = Workspace.fresh('in');
    final dest = File('${dir.path}/${_safeName(f.name)}');
    final path = f.path;
    if (path != null) {
      await File(path).copy(dest.path);
    } else {
      final sink = dest.openWrite();
      await sink.addStream(f.readAsByteStream());
      await sink.close();
    }
    out.add(Picked(f.name, dest.path, await dest.length()));
  }
  return out;
}

/// Reads one small text file the user picks (a key file), or null when cancelled.
Future<String?> pickText() async {
  final f = await FilePicker.pickFile();
  if (f == null) return null;
  final bytes = await f.readAsBytes();
  if (bytes.length > 1 << 20) throw const FormatException('File too large for a key');
  return utf8.decode(bytes, allowMalformed: true);
}

String _safeName(String name) {
  final n = name.replaceAll(RegExp(r'[/\\]'), '_');
  return n.isEmpty || n == '.' || n == '..' ? 'file' : n;
}

String baseName(String path) => path.split(RegExp(r'[/\\]')).last;

/// Every file under [dir], for sharing an unpacked folder.
List<File> filesUnder(String dir) =>
    Directory(dir).listSync(recursive: true, followLinks: false).whereType<File>().toList()
      ..sort((a, b) => a.path.compareTo(b.path));

Future<void> shareFiles(List<String> paths) =>
    SharePlus.instance.share(ShareParams(files: [for (final p in paths) XFile(p)]));

Future<void> shareText(String text, {String? subject}) =>
    SharePlus.instance.share(ShareParams(text: text, subject: subject));

/// Asks where to save the file and writes it there. Returns false when cancelled.
Future<bool> saveFile(String path) async {
  final uri = await FilePicker.saveFile(fileName: baseName(path), bytes: await File(path).readAsBytes());
  return uri != null;
}

/// Saves text (a key) as a file the user picks a place for.
Future<bool> saveText(String fileName, String text) async {
  final uri = await FilePicker.saveFile(fileName: fileName, bytes: utf8.encode(text), mimeType: 'text/plain');
  return uri != null;
}

String formatSize(int bytes) {
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  var v = bytes.toDouble();
  var u = 0;
  while (v >= 1000 && u < units.length - 1) {
    v /= 1000;
    u++;
  }
  return u == 0 ? '$bytes B' : '${v.toStringAsFixed(v < 10 ? 1 : 0)} ${units[u]}';
}
