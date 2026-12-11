import 'dart:convert';
import 'dart:io';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/services.dart';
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

/// A picked file or folder, copied into the workspace.
class Picked {
  Picked(this.name, this.path, this.size, {this.isDir = false, this.files = 1});
  final String name;
  final String path;
  final int size;
  final bool isDir;

  /// How many files a folder holds.
  final int files;

  void delete() {
    try {
      File(path).parent.deleteSync(recursive: true);
    } catch (_) {}
  }
}

/// The Android side of file handling, in `MainActivity.kt`.
const _native = MethodChannel('agevault/files');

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

/// Lets the user pick a folder and copies it, with everything in it, into the workspace.
/// Returns null when cancelled.
Future<Picked?> pickFolder() async {
  final uri = await FilePicker.pickDirectory();
  if (uri == null) return null;
  final dir = Workspace.fresh('in');
  if (uri.scheme == 'file') {
    final src = Directory(uri.toFilePath());
    final dest = Directory('${dir.path}/${baseName(src.path)}');
    var size = 0, count = 0;
    for (final e in src.listSync(recursive: true, followLinks: false)) {
      final rel = e.path.substring(src.path.length);
      if (e is Directory) {
        Directory('${dest.path}$rel').createSync(recursive: true);
      } else if (e is File) {
        File('${dest.path}$rel').parent.createSync(recursive: true);
        await e.copy('${dest.path}$rel');
        size += e.lengthSync();
        count++;
      }
    }
    dest.createSync(recursive: true);
    return Picked(baseName(src.path), dest.path, size, isDir: true, files: count);
  }
  final r = await _native.invokeMapMethod<String, Object?>('copyTree', {'uri': '$uri', 'dir': dir.path});
  if (r == null) return null;
  return Picked(
    r['name'] as String,
    r['path'] as String,
    (r['size'] as num).toInt(),
    isDir: true,
    files: (r['files'] as num).toInt(),
  );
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

String baseName(String path) => path.split(RegExp(r'[/\\]')).where((s) => s.isNotEmpty).last;

/// Every file under [dir], for sharing an unpacked folder.
List<File> filesUnder(String dir) =>
    Directory(dir).listSync(recursive: true, followLinks: false).whereType<File>().toList()
      ..sort((a, b) => a.path.compareTo(b.path));

Future<void> shareFiles(List<String> paths) =>
    SharePlus.instance.share(ShareParams(files: [for (final p in paths) XFile(p)]));

Future<void> shareText(String text, {String? subject}) =>
    SharePlus.instance.share(ShareParams(text: text, subject: subject));

/// Saves files and folders where the user chooses. One file gets a save dialog, so it can
/// be renamed; anything more goes into a folder the user picks. Files are streamed, never
/// read whole. Returns how many items were saved, 0 when cancelled.
Future<int> saveAll(List<String> paths) async {
  if (paths.isEmpty) return 0;
  if (paths.length == 1 && FileSystemEntity.isFileSync(paths.single)) {
    final path = paths.single;
    final data = File(path).openRead().map(Uint8List.fromList);
    final uri = FilePicker.supportsSaveFileFromStream
        ? await FilePicker.saveFileFromStream(fileName: baseName(path), data: data)
        : await FilePicker.saveFile(fileName: baseName(path), bytes: await File(path).readAsBytes());
    return uri == null ? 0 : 1;
  }
  final tree = await FilePicker.pickDirectory();
  if (tree == null) return 0;
  if (tree.scheme == 'file') {
    final to = tree.toFilePath();
    for (final p in paths) {
      await _copyInto(p, to);
    }
    return paths.length;
  }
  final n = await _native.invokeMethod<int>('saveToTree', {'uri': '$tree', 'paths': paths});
  return n ?? 0;
}

Future<void> _copyInto(String path, String dir) async {
  final name = baseName(path);
  if (FileSystemEntity.isDirectorySync(path)) {
    final dest = Directory('$dir/$name')..createSync(recursive: true);
    for (final e in Directory(path).listSync(followLinks: false)) {
      await _copyInto(e.path, dest.path);
    }
  } else {
    await File(path).copy('$dir/$name');
  }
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
