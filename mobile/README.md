# AgeVault mobile

The Android and iOS app, in Flutter. Encryption runs in Rust: `rust/` wraps the shared
`agevault-core` crate and is bridged to Dart with flutter_rust_bridge.

## Screens

Three tabs, Vault / Keys / Settings, following the mobile design canvas:

- **Vault**: Choose Files or Choose Folder. `.age` files open the Decrypt page, anything
  else the Encrypt page. Recent lists this session's batches (kept in memory only).
- **Encrypt**: passphrase (Suggest copies it to the clipboard; strength meter) or public
  keys (Paste, From file, My key). Options: pack everything into one archive, and the
  folder format (ZIP / 7z).
- **Decrypt**: passphrase or private key (Paste, From file, My key).
- **Done**: the results, then Save to Files… (one file through the system save dialog,
  several or a folder into a folder you pick) or Share….
- **Keys**: generate a post-quantum or X25519 key pair; share, copy or export the public
  key; export the private key after a warning.
- **Settings**: appearance (system / light / dark) and language.

The widgets these screens share are in `lib/ui.dart`, the colours in `lib/theme.dart`.

On Android, AgeVault also takes files from other apps, through Share or Open with:
`.age` files land on Decrypt, anything else on Encrypt, and shared text is read as
public keys. `MainActivity.kt` receives them and copies them into the workspace when the
Dart side asks (`lib/inbox.dart`). The activity is `singleTask`, so a share always reaches
the one running copy of the app instead of starting a second one that would clear its
workspace.

## How files are handled

On Android the file picker returns `content://` URIs, which Rust cannot open, so every
picked file is copied into the app's cache (`lib/files.dart`). A picked folder comes back
as a document tree URI: `FileBridge.kt` copies the tree into the cache, and saves output
into a picked tree the same way. Output goes to the cache too. The cache workspace is emptied each time the app starts. Like the desktop app, the app
remembers the key mode and the last public keys that worked, never passphrases or private
keys.

## Develop

```sh
flutter run                                  # on a device or emulator
flutter test integration_test -d <device>    # Rust core round trips on the device
flutter_rust_bridge_codegen generate         # after changing rust/src/api
```

Languages: English and 简体中文, from the system locale or picked in Settings (`lib/strings.dart`).
