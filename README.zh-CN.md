<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/header-zh-dark.svg">
    <img alt="岁密匣 AgeVault：简洁、现代的文件与文件夹加密工具，基于 age" width="640" src="assets/brand/header-zh-light.svg">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/Karllzy/AgeVault/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Karllzy/AgeVault/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="许可证：MIT" src="https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF%E8%AF%81-MIT-0071E3"></a>
  <img alt="平台：Windows、macOS、Linux" src="https://img.shields.io/badge/%E5%B9%B3%E5%8F%B0-Windows%20%7C%20macOS%20%7C%20Linux-6E6E73">
  <img alt="使用 Rust 编写" src="https://img.shields.io/badge/Rust-2024-1D1D1F?logo=rust">
</p>

<p align="center">
  <a href="#下载">下载</a> ·
  <a href="#从源码构建">从源码构建</a> ·
  <a href="#文件夹加密的工作方式">工作方式</a> ·
  <a href="README.md">English</a>
</p>

<p align="center">一款现代、快速、支持多语言的桌面加密工具，基于 <a href="https://age-encryption.org">age</a> 加密文件和文件夹。</p>

<p align="center">
  <img src="docs/screenshots/ready-zh.png" width="560" alt="岁密匣的简洁窗口：使用建议的强密码加密一个文件夹和两个文件">
</p>

使用 Rust 编写，界面采用 [GPUI](https://www.gpui.rs)（Zed 编辑器背后的 GPU 加速 UI 框架）和 [gpui-kit](https://gpui-kit.com)。加密使用官方 [`age`](https://crates.io/crates/age) Rust 库，生成的文件与 `age`、`rage` 等工具完全兼容。

**岁密匣**这个名字里，「岁」取自 age（年岁），「密匣」是收藏秘密的小匣子。

## 截图

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/drop-zh.png" alt="空白的简洁窗口：拖入文件即加密，拖入 .age 文件即解密"></td>
    <td width="50%"><img src="docs/screenshots/public-key-zh.png" alt="深色主题下的公钥加密"></td>
  </tr>
  <tr>
    <td align="center"><b>拖入即用</b>：一个窗口，一个拖放区域。</td>
    <td align="center"><b>密码或公钥</b>：自动记住上次使用的公钥。</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/full-view-zh.png" alt="带侧边栏的完整视图，显示待加密项目和最近任务"></td>
  </tr>
  <tr>
    <td colspan="2" align="center"><b>完整视图</b>：侧边栏包含加密、解密、密钥和最近完成的任务。</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/keys-warning-zh.png" alt="导出私钥前的安全提示"></td>
  </tr>
  <tr>
    <td colspan="2" align="center"><b>可分发的密钥</b>：导出公钥分享给他人；导出私钥前会先提醒你妥善保管。</td>
  </tr>
</table>

## 功能

- **拖入即用**：简洁窗口本身就是一个拖放区域。拖入文件或文件夹即加密，拖入 `.age` 文件即解密。输入密码（或使用自动生成的强密码）后按回车即可。批量选项、密钥与接收者在**完整视图**中，一键切换到侧边栏布局。
- **加密文件夹**：拖入文件夹后，AgeVault 会先将其打包为单个 **ZIP** 或 **7z** 文件，再加密为 `名称.zip.age` / `名称.7z.age`；解密时会自动解压还原文件夹。
- **密码或公钥**：可用密码（scrypt）加密，也可加密给任意多个接收者，支持抗量子 `age1pq1…`、经典 `age1…` 以及 `ssh-ed25519` / `ssh-rsa` 公钥。
- **生成密钥**：可生成抗量子（ML-KEM-768 + X25519）或经典 X25519 密钥对，支持一键复制，或按 `age-keygen` 的格式保存私钥。
- **批量处理**：可拖放任意数量的文件和文件夹，逐个处理，带进度条，可随时取消。
- **ASCII 封装**：可选的文本格式输出，解密时自动识别。
- **默认安全**：结果先写入临时文件，完成后才移动到目标位置。即使密钥错误或文件被篡改，也不会留下不完整的明文。不会覆盖已有文件，会自动改名（如 `photos (1)`）。压缩包中试图跳出输出目录的路径会被拒绝。
- **5 种语言**：English、简体中文、繁體中文、日本語、Français，默认跟随系统语言，可随时切换。
- **浅色 / 深色主题**：默认跟随系统外观。
- **精心设计的界面**：自绘图标、胶囊按钮与分组列表，简洁的类 Apple 风格，只有一种蓝色强调色。通过命令行传入（或拖到 exe 上）的文件会直接载入窗口。
- **记住你的习惯**：密码加密与公钥加密各有独立页面，在密钥输入框上方用标签页切换。AgeVault 会打开你上次使用的页面，并记住上次成功使用的公钥；侧边栏列出最近完成的任务，点击即可在文件夹中显示结果。密码与私钥永远不会被保存。
- **可分发的密钥**：生成密钥对后，可将公钥导出为文件分发给他人。导出私钥前会弹出警告：私钥一旦丢失，文件将永远无法解密；一旦泄露，任何人都能解密。
- **小巧的原生程序**：不依赖 Electron 或网页视图。

## 下载

每个 [GitHub Release](../../releases) 都附带 Windows、macOS 和 Linux 版本；每次推送的构建产物也可在 *Actions → Artifacts* 中下载。

## 从源码构建

环境要求：

- Rust stable（1.87 或更高版本）：<https://rustup.rs>
- **Windows**：Visual Studio Build Tools，需安装“使用 C++ 的桌面开发”工作负载（包含 Windows SDK）
- **macOS**：Xcode 命令行工具
- **Linux**：`libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libfontconfig-dev libx11-xcb-dev libxcb1-dev libvulkan-dev`

```sh
git clone https://github.com/<you>/agevault.git
cd agevault
cargo run --release     # 编译并运行
cargo test              # 运行加密 / 压缩相关测试
```

## 文件夹加密的工作方式

| 加密对象               | 生成文件              | 解密后得到                 |
| ---------------------- | --------------------- | -------------------------- |
| `report.pdf`           | `report.pdf.age`      | `report.pdf`               |
| `photos/`（选择 ZIP）  | `photos.zip.age`      | `photos/`（自动解压）      |
| `photos/`（选择 7z）   | `photos.7z.age`       | `photos/`（自动解压）      |

`.zip.age` / `.7z.age` 都是标准的 age 文件，不使用本软件也能用 `age` 命令行工具解密，再用任意压缩软件解压：

```sh
age -d -o photos.zip photos.zip.age && unzip photos.zip -d photos
```

如果想保留解密后的压缩包，请在“解密”页关闭 **自动解压文件夹**。

> **注意**：打包或解压文件夹期间，输出目录中会短暂存在一个未加密的临时压缩包，操作完成后会立即删除。如果这对你很重要，请将输出目录设在加密磁盘上。

## 许可证

MIT，详见 [LICENSE](LICENSE)。
