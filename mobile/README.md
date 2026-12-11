# AgeVault mobile

The Android and iOS app, in Flutter. Encryption runs in Rust: `rust/` wraps the shared
`agevault-core` crate and is bridged to Dart with flutter_rust_bridge.

## Screens

- **Encrypt**: add files, then encrypt each one, or pack them into one ZIP / 7z archive
  first. Passphrase (with Suggest and a strength meter) or public keys.
- **Decrypt**: add `.age` files; passphrase or private key (pasted or loaded from a file).
- **Keys**: generate a post-quantum or X25519 key pair, share the public key, export the
  private key after a warning, or hand either one to the other tabs.

Results are shared through the system share sheet or saved with the system save dialog.

On Android, AgeVault also takes files from other apps, through Share or Open with:
`.age` files land on Decrypt, anything else on Encrypt, and shared text is read as
public keys. `MainActivity.kt` receives them and copies them into the workspace when the
Dart side asks (`lib/inbox.dart`). The activity is `singleTask`, so a share always reaches
the one running copy of the app instead of starting a second one that would clear its
workspace.

## How files are handled

On Android the file picker returns `content://` URIs, which Rust cannot open, so every
picked file is copied into the app's cache (`lib/files.dart`). Output goes to the cache
too. The cache workspace is emptied each time the app starts. Like the desktop app, the app
remembers the key mode and the last public keys that worked, never passphrases or private
keys.

## Develop

```sh
flutter run                                  # on a device or emulator
flutter test integration_test -d <device>    # Rust core round trips on the device
flutter_rust_bridge_codegen generate         # after changing rust/src/api
```

Languages: English and 简体中文, picked from the system locale (`lib/strings.dart`).
