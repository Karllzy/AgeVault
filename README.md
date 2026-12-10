<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/header-en-dark.svg">
    <img alt="AgeVault (岁密匣): simple, modern file and folder encryption with age" width="640" src="assets/brand/header-en-light.svg">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/Karllzy/AgeVault/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Karllzy/AgeVault/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-0071E3"></a>
  <img alt="Platforms: Windows, macOS, Linux" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-6E6E73">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-2024-1D1D1F?logo=rust">
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#how-folder-encryption-works">How it works</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">A modern, fast, multilingual desktop app for encrypting files and folders with <a href="https://age-encryption.org">age</a>.</p>

<p align="center">
  <img src="docs/screenshots/ready-en.png" width="560" alt="AgeVault's compact window, ready to encrypt a folder and two files with a suggested passphrase">
</p>

Built in Rust with [GPUI](https://www.gpui.rs) (the GPU-accelerated UI framework behind the Zed editor) and [gpui-kit](https://gpui-kit.com). Encryption uses the official [`age`](https://crates.io/crates/age) Rust library, so files are fully compatible with `age`, `rage` and other age tools.

Its Chinese name, **岁密匣** (suì mì xiá), reads as "the secret casket of age": 岁 is a play on *age*, and 密匣 is a small box for keeping secrets.

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/drop-en.png" alt="Empty compact window: drop files to encrypt, or .age files to decrypt"></td>
    <td width="50%"><img src="docs/screenshots/public-key-en.png" alt="Encrypting with public keys, in the dark theme"></td>
  </tr>
  <tr>
    <td align="center"><b>Drop to seal or open.</b> One window, one drop target.</td>
    <td align="center"><b>Passphrase or public keys.</b> The last keys used are remembered.</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/full-view-en.png" alt="Full view with sidebar, queued items and recent tasks"></td>
  </tr>
  <tr>
    <td colspan="2" align="center"><b>Full view.</b> A sidebar with Encrypt, Decrypt, Keys and your recent tasks.</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/keys-warning-en.png" alt="Keys page asking for confirmation before exporting the private key"></td>
  </tr>
  <tr>
    <td colspan="2" align="center"><b>Keys you can hand out.</b> Export the public key to share; exporting the private key asks first.</td>
  </tr>
</table>

## Features

- **Drop and go.** The compact window is one big drop target. Drop files or folders to encrypt them; drop `.age` files to decrypt them. Type a passphrase (or let AgeVault suggest a strong one) and press Enter. Batch options, keys and recipients live in the **full view**, a sidebar layout one click away.
- **Encrypt folders.** Drop in a folder and AgeVault packs it into a single **ZIP** or **7z** archive, then encrypts it to `name.zip.age` / `name.7z.age`. When you decrypt, the folder is unpacked again automatically.
- **Passphrase or public keys.** Encrypt with a passphrase (scrypt), or to any number of recipients: post-quantum `age1pq1…`, classic `age1…`, or `ssh-ed25519` / `ssh-rsa` public keys.
- **Key generation.** Create post-quantum (ML-KEM-768 + X25519) or classic X25519 key pairs. Copy them, or save the private key in the same format `age-keygen` writes.
- **Batch processing.** Drag and drop any number of files and folders. Each is processed separately, with a progress bar and a cancel button.
- **ASCII armor.** Optional PEM-style text output. Armored files are detected automatically on decryption.
- **Safe by default.** Output is written to a temporary file and only moved into place when complete, so a wrong key or a tampered file never leaves partial plaintext behind. Existing files are never overwritten: AgeVault picks a free name such as `photos (1)`. Archive entries that try to escape the output folder are rejected.
- **5 languages.** English, 简体中文, 繁體中文, 日本語 and Français. The system language is picked automatically, and you can switch any time.
- **Light and dark themes.** Follows the system appearance until you choose a theme.
- **Its own look.** A custom icon set, pill buttons and grouped lists in an Apple-like style, with one blue accent. Files passed on the command line (or dropped on the exe) open straight into the window.
- **Remembers for you.** Passphrase and public-key encryption each have their own page, switched with tabs above the key field. AgeVault reopens the page you used last, remembers the public keys that last worked, and the sidebar lists recent tasks; click one to show the result in its folder. Passphrases and private keys are never saved.
- **Keys you can hand out.** Generate a key pair and export the public key as a file to share. Exporting the private key first shows a warning: lose it and the files can never be decrypted; leak it and anyone can decrypt them.
- **Small native binary.** No Electron and no web view.

## Download

Prebuilt binaries for Windows, macOS and Linux are attached to each [GitHub release](../../releases). CI builds every push; the files are under *Actions → artifacts*.

## Build from source

Requirements:

- Rust (stable, 1.87 or newer): <https://rustup.rs>
- **Windows:** Visual Studio Build Tools with the "Desktop development with C++" workload, including the Windows SDK
- **macOS:** Xcode command-line tools
- **Linux:** `libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libfontconfig-dev libx11-xcb-dev libxcb1-dev libvulkan-dev`

```sh
git clone https://github.com/<you>/agevault.git
cd agevault
cargo run --release     # build and start
cargo test              # run the encryption / archive tests
```

The release binary is written to `target/release/agevault(.exe)`.

## How folder encryption works

| You encrypt            | You get               | Decrypting gives you                     |
| ---------------------- | --------------------- | ---------------------------------------- |
| `report.pdf`           | `report.pdf.age`      | `report.pdf`                             |
| `photos/` (ZIP chosen) | `photos.zip.age`      | `photos/` (unpacked automatically)       |
| `photos/` (7z chosen)  | `photos.7z.age`       | `photos/` (unpacked automatically)       |

The `.zip.age` / `.7z.age` files are ordinary age files. Anyone can decrypt them with the `age` command-line tool and unpack the archive with any zip / 7-Zip program:

```sh
age -d -o photos.zip photos.zip.age && unzip photos.zip -d photos
```

Turn off **Unpack folders automatically** on the Decrypt tab to keep the decrypted archive as a file.

> **Note:** while a folder is being packed or unpacked, a temporary plaintext archive exists in the output folder. It is deleted as soon as the operation finishes. If that matters for your threat model, choose an output folder on an encrypted drive.

## Project layout

```
src/
  main.rs      app start-up, window, theme
  app.rs       the window: compact drop view and full sidebar view
  ui.rs        design tokens, icon set, pill buttons, segmented controls, grouped lists
  jobs.rs      encrypt / decrypt files and folders, progress, safe output
  crypto.rs    age recipients, identities, key generation
  archive.rs   ZIP / 7z packing and unpacking
  i18n.rs      translations (compile-time checked: a missing string is a build error)
  settings.rs  preferences saved in the user config folder
assets/
  icons/       the custom icon set (SVG, 24 grid, 1.7 stroke)
  app-icon.*   app icon (SVG for the UI, ICO embedded in the Windows exe by build.rs)
```

### Adding a language

1. Add a variant to `Lang` in `src/i18n.rs` and list it in `Lang::ALL`.
2. Copy the `EN` constant, translate it, and return it from `Lang::strings`.
3. Add the language's native name to `native_name` and its locale code to `from_locale`.

The compiler will flag any string you forgot.

## Settings

Preferences (language, theme, archive format, armor and so on) are stored in:

- Windows: `%APPDATA%\AgeVault\settings.json`
- macOS: `~/Library/Application Support/AgeVault/settings.json`
- Linux: `~/.config/AgeVault/settings.json`

Keys and passphrases are **never** saved.

## License

MIT. See [LICENSE](LICENSE).
