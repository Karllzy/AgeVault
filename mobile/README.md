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

## Mobile CI and distribution

[CI](../.github/workflows/ci.yml) runs on pull requests, pushes to main or ci/mobile-checks and
v-prefixed tag pushes. The desktop matrix and its Release uploads are independent
of the mobile checks. A failed mobile job blocks APK publication only. Applying
the patch does not rebuild old tags or add assets to v0.1.1.

- **Android** builds a universal APK in release mode. The app Gradle project
  currently signs it with a disposable debug key. Download `android-test-only-*`
  from Actions within seven days for testing. This APK is publicly accessible to
  users with artifact access and must never be distributed as an official build.
  Its certificate can change between runs. Use an isolated emulator to avoid
  replacing an installation or losing local keys and data.
- **Regression** runs Dart analysis and `integration_test/core_test.dart` on
  an API 35 x86_64 emulator with the real Rust bridge. It checks passphrases,
  incorrect keys, file round trips, recipient parsing, ZIP and 7z extraction,
  empty entries and exact file modification times. The desktop matrix still
  runs the Cargo workspace tests, including cross-time-zone tests.
- **iOS** checks a device build with `flutter build ios --release --no-codesign`,
  including the arm64 slice and an exported Rust symbol. Flutter manages SwiftPM
  and the CocoaPods fallback for the bridge. No IPA, installation, simulator
  test or TestFlight upload is performed. App Store or TestFlight distribution
  requires an Apple Developer Program team, a registered bundle ID matching
  `io.github.karllzy.agevault`, a distribution identity with its private key,
  matching provisioning (or managed signing), an App Store Connect app and
  upload credentials. Archive, sign and export in a separate protected job.

The [setup action](../.github/actions/mobile-setup/action.yml) pins Flutter
3.50.3 and installs the matching Android SDK and NDK. Update them together when
changing Flutter. Keep the generated bridge files and lockfiles committed.
CI uses the Cargo workspace version instead of the Flutter template version
and the CI run number for the build number. Before distribution, ensure this
number exceeds every earlier distributed version code for this app ID.

### Enable signed Android releases

Publication is disabled by default. No signing credentials are needed for PRs,
ordinary builds or iOS validation.

1. Create the GitHub environment `android-release`. Restrict deployments to
   trusted release tags, protect tag creation and require a reviewer. Review
   the tagged workflow and commit before approval.
2. Store the following **environment secrets**. Use a dedicated, backed-up
   release keystore. Updates to existing installations need the same signing
   identity. Never commit the keystore or print its contents.

   | Secret | Value |
   | --- | --- |
   | `ANDROID_KEYSTORE_BASE64` | Base64 encoding of the binary JKS or PKCS12 keystore |
   | `ANDROID_STORE_PASSWORD` | Keystore password |
   | `ANDROID_KEY_ALIAS` | Private key alias |
   | `ANDROID_KEY_PASSWORD` | Private key password |

3. Set the environment variable under GitHub Actions **Variables** named
   `ANDROID_CERT_SHA256` to the trusted signing certificate's SHA-256 fingerprint
   (64 hexadecimal digits, no colons). Obtain it independently with
   `keytool -list -v -keystore <file> -alias <alias>`. This is the certificate
   fingerprint, distinct from the checksum of the finished APK.
4. Set the **repository variable** `ANDROID_PUBLISH` to `true` before pushing
   a new stable `vX.Y.Z` tag matching `[workspace.package].version` in the root
   Cargo.toml. Leave it unset to keep publishing desktop assets only.

On Karllzy/AgeVault the signing job waits for all three desktop builds, both
mobile builds and the emulator suite. A fresh runner downloads only this run's
APK by artifact ID. It replaces the test signature with `apksigner`, checks
the sole signer against the expected fingerprint, removes the temporary
keystore and attaches `agevault-android.apk` and `agevault-android.apk.sha256`
to the existing writable GitHub Release. Missing credentials or a failed
verification stop the job. Existing assets are never overwritten. No Google
Play upload occurs. Play distribution requires a separate store publishing
setup and, for a new app, a signed Android App Bundle.
