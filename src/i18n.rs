//! UI translations.
//!
//! Every language is a `Strings` value, so the compiler guarantees that no
//! translation is missing a field. To add a language: add a `Lang` variant,
//! a `Strings` constant and a line in `Lang::ALL` / `Lang::strings`.

use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Lang {
    En = 0,
    ZhHans = 1,
    ZhHant = 2,
    Ja = 3,
    Fr = 4,
}

impl Lang {
    pub const ALL: [Lang; 5] = [Lang::En, Lang::ZhHans, Lang::ZhHant, Lang::Ja, Lang::Fr];

    /// The language's own name, shown in the language picker.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::ZhHans => "简体中文",
            Lang::ZhHant => "繁體中文",
            Lang::Ja => "日本語",
            Lang::Fr => "Français",
        }
    }

    pub fn from_native_name(name: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.native_name() == name)
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::En => &EN,
            Lang::ZhHans => &ZH_HANS,
            Lang::ZhHant => &ZH_HANT,
            Lang::Ja => &JA,
            Lang::Fr => &FR,
        }
    }

    /// Picks a language from a BCP-47 locale such as `zh-CN`, `zh-Hant-TW` or `fr-FR`.
    pub fn from_locale(locale: &str) -> Lang {
        let l = locale.to_ascii_lowercase().replace('_', "-");
        if l.starts_with("zh") {
            if l.contains("hant") || l.ends_with("-tw") || l.ends_with("-hk") || l.ends_with("-mo")
            {
                Lang::ZhHant
            } else {
                Lang::ZhHans
            }
        } else if l.starts_with("ja") {
            Lang::Ja
        } else if l.starts_with("fr") {
            Lang::Fr
        } else {
            Lang::En
        }
    }

    pub fn system() -> Lang {
        sys_locale::get_locale()
            .map(|l| Lang::from_locale(&l))
            .unwrap_or(Lang::En)
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    Lang::ALL[CURRENT.load(Ordering::Relaxed) as usize]
}

/// The strings for the current language.
pub fn t() -> &'static Strings {
    lang().strings()
}

pub struct Strings {
    pub drop_title: &'static str,
    pub tab_encrypt: &'static str,
    pub tab_decrypt: &'static str,
    pub tab_keys: &'static str,
    pub toggle_theme: &'static str,

    pub choose_files: &'static str,
    pub choose_folder: &'static str,
    pub drop_sub: &'static str,
    pub add_files: &'static str,
    pub add_folder: &'static str,
    pub clear: &'static str,
    pub remove: &'static str,
    /// `{}` is replaced by the archive format, e.g. "ZIP".
    pub folder_will_pack: &'static str,

    pub passphrase: &'static str,
    pub confirm_passphrase: &'static str,
    pub public_keys: &'static str,
    pub recipients_placeholder: &'static str,
    pub private_key: &'static str,
    pub identity_placeholder: &'static str,
    pub load_from_file: &'static str,

    pub folder_format: &'static str,
    pub armor: &'static str,
    pub auto_extract: &'static str,
    pub output_folder: &'static str,
    pub same_as_source: &'static str,
    pub choose: &'static str,
    pub reset: &'static str,

    pub encrypt: &'static str,
    pub decrypt: &'static str,
    pub cancel: &'static str,
    pub stage_compressing: &'static str,
    pub stage_encrypting: &'static str,
    pub stage_decrypting: &'static str,
    pub stage_extracting: &'static str,
    pub results: &'static str,
    pub show_in_folder: &'static str,
    /// `{ok}` and `{fail}` are replaced by counts.
    pub summary: &'static str,

    pub err_no_items: &'static str,
    pub err_pass_empty: &'static str,
    pub err_pass_mismatch: &'static str,
    pub err_no_identity: &'static str,
    pub err_no_recipients: &'static str,
    pub err_wrong_key: &'static str,
    pub err_needs_passphrase: &'static str,
    pub err_needs_identity: &'static str,
    pub err_cancelled: &'static str,

    pub keys_intro: &'static str,
    pub generate: &'static str,
    pub post_quantum: &'static str,
    pub pq_hint: &'static str,
    pub public_key: &'static str,
    pub secret_key: &'static str,
    pub copy: &'static str,
    pub copied: &'static str,
    pub save_key: &'static str,
    /// `{}` is replaced by a path.
    pub saved_to: &'static str,
    pub use_for_encrypt: &'static str,
    pub use_for_decrypt: &'static str,

    pub will_encrypt: &'static str,
    pub will_decrypt: &'static str,
    pub switch_mode: &'static str,
    pub options: &'static str,
    pub suggest: &'static str,
    pub strength: [&'static str; 4],
    pub done: &'static str,
    pub full_view: &'static str,
    pub compact_view: &'static str,
    /// `{n}` is replaced by a count.
    pub and_more: &'static str,
    pub binary: &'static str,
    pub armored: &'static str,
    pub items: &'static str,
    pub recent: &'static str,
    pub no_history: &'static str,
    pub clear_history: &'static str,
    pub enc_by_pass: &'static str,
    pub enc_by_key: &'static str,
    pub dec_by_pass: &'static str,
    pub dec_by_key: &'static str,
    pub export_public: &'static str,
    pub warn_title: &'static str,
    pub warn_body: &'static str,
    pub warn_ok: &'static str,
    /// The app's name in this language, shown in the title bar.
    pub app_name: &'static str,
}

pub const EN: Strings = Strings {
    drop_title: "Drop to seal or open",
    tab_encrypt: "Encrypt",
    tab_decrypt: "Decrypt",
    tab_keys: "Keys",
    toggle_theme: "Toggle light / dark theme",

    choose_files: "Choose Files…",
    choose_folder: "Choose Folder…",
    drop_sub: "Files and folders are encrypted. .age files are opened.",
    add_files: "Add files",
    add_folder: "Add folder",
    clear: "Clear",
    remove: "Remove",
    folder_will_pack: "Folder · packed as {} before encryption",

    passphrase: "Passphrase",
    confirm_passphrase: "Confirm passphrase",
    public_keys: "Public keys",
    recipients_placeholder: "One per line: age1pq1…, age1… or ssh-ed25519 …",
    private_key: "Private key",
    identity_placeholder: "Paste AGE-SECRET-KEY-… or load a key file",
    load_from_file: "Load from file…",

    folder_format: "Folder archive format",
    armor: "ASCII armor (text output, larger)",
    auto_extract: "Unpack folders automatically",
    output_folder: "Output folder",
    same_as_source: "Same folder as the source",
    choose: "Choose…",
    reset: "Reset",

    encrypt: "Encrypt",
    decrypt: "Decrypt",
    cancel: "Cancel",
    stage_compressing: "Compressing",
    stage_encrypting: "Encrypting",
    stage_decrypting: "Decrypting",
    stage_extracting: "Unpacking",
    results: "Results",
    show_in_folder: "Show in folder",
    summary: "{ok} succeeded, {fail} failed",

    err_no_items: "Add at least one file or folder first.",
    err_pass_empty: "Enter a passphrase.",
    err_pass_mismatch: "The passphrases do not match.",
    err_no_identity: "Add a private key first.",
    err_no_recipients: "Add at least one public key.",
    err_wrong_key: "Wrong passphrase or key, or the file has been modified.",
    err_needs_passphrase: "This file was encrypted with a passphrase.",
    err_needs_identity: "This file was encrypted to a public key; use a private key.",
    err_cancelled: "Cancelled",

    keys_intro: "Give your public key to anyone who wants to send you encrypted files. Keep the private key safe: whoever has it can decrypt them.",
    generate: "Generate new key pair",
    post_quantum: "Post-quantum key (recommended)",
    pq_hint: "Post-quantum keys need age 1.3 or later. Turn this off to stay compatible with older age tools.",
    public_key: "Public key: share this",
    secret_key: "Private key: keep it secret",
    copy: "Copy",
    copied: "Copied to clipboard",
    save_key: "Export private key…",
    saved_to: "Saved to {}",
    use_for_encrypt: "Use for encryption",
    use_for_decrypt: "Use for decryption",

    will_encrypt: "Will encrypt",
    will_decrypt: "Will decrypt",
    switch_mode: "Switch between encrypt and decrypt",
    options: "Options",
    suggest: "Suggest",
    strength: ["Weak", "Fair", "Good", "Strong"],
    done: "Done",
    full_view: "Full view",
    compact_view: "Compact view",
    and_more: "and {n} more",
    binary: "Binary",
    armored: "Armored",
    items: "Items",
    recent: "Recent",
    no_history: "Finished tasks appear here.",
    clear_history: "Clear history",
    enc_by_pass: "Encrypt with passphrase",
    enc_by_key: "Encrypt with public keys",
    dec_by_pass: "Decrypt with passphrase",
    dec_by_key: "Decrypt with private key",
    export_public: "Export public key…",
    warn_title: "Keep your private key safe",
    warn_body: "Your private key is the only way to open files encrypted to its public key. If you lose it, those files can never be decrypted. If anyone else gets it, they can decrypt every one of them, and the files are no longer safe. Store it somewhere secure and never send it to anyone.",
    warn_ok: "I understand, export",
    app_name: "AgeVault",
};

pub const ZH_HANS: Strings = Strings {
    drop_title: "拖入以加密或解密",
    tab_encrypt: "加密",
    tab_decrypt: "解密",
    tab_keys: "密钥",
    toggle_theme: "切换浅色 / 深色主题",

    choose_files: "选择文件…",
    choose_folder: "选择文件夹…",
    drop_sub: "文件和文件夹会被加密，.age 文件会被解密。",
    add_files: "添加文件",
    add_folder: "添加文件夹",
    clear: "清空",
    remove: "移除",
    folder_will_pack: "文件夹 · 加密前将打包为 {}",

    passphrase: "密码",
    confirm_passphrase: "确认密码",
    public_keys: "公钥",
    recipients_placeholder: "每行一个：age1pq1…、age1… 或 ssh-ed25519 …",
    private_key: "私钥",
    identity_placeholder: "粘贴 AGE-SECRET-KEY-… 或载入密钥文件",
    load_from_file: "从文件载入…",

    folder_format: "文件夹打包格式",
    armor: "ASCII 封装（文本格式，体积更大）",
    auto_extract: "自动解压文件夹",
    output_folder: "输出位置",
    same_as_source: "与源文件相同的文件夹",
    choose: "选择…",
    reset: "重置",

    encrypt: "加密",
    decrypt: "解密",
    cancel: "取消",
    stage_compressing: "正在压缩",
    stage_encrypting: "正在加密",
    stage_decrypting: "正在解密",
    stage_extracting: "正在解压",
    results: "结果",
    show_in_folder: "在文件夹中显示",
    summary: "成功 {ok} 个，失败 {fail} 个",

    err_no_items: "请先添加至少一个文件或文件夹。",
    err_pass_empty: "请输入密码。",
    err_pass_mismatch: "两次输入的密码不一致。",
    err_no_identity: "请先提供私钥。",
    err_no_recipients: "请至少添加一个公钥。",
    err_wrong_key: "密码或密钥错误，或文件已被篡改。",
    err_needs_passphrase: "此文件是用密码加密的。",
    err_needs_identity: "此文件是用公钥加密的，请使用私钥解密。",
    err_cancelled: "已取消",

    keys_intro: "把公钥分享给需要向你发送加密文件的人。请妥善保管私钥：任何拿到它的人都能解密这些文件。",
    generate: "生成新密钥对",
    post_quantum: "抗量子密钥（推荐）",
    pq_hint: "抗量子密钥需要 age 1.3 或更高版本。关闭此项可兼容旧版 age 工具。",
    public_key: "公钥：可以分享",
    secret_key: "私钥：务必保密",
    copy: "复制",
    copied: "已复制到剪贴板",
    save_key: "导出私钥…",
    saved_to: "已保存到 {}",
    use_for_encrypt: "用于加密",
    use_for_decrypt: "用于解密",

    will_encrypt: "将加密",
    will_decrypt: "将解密",
    switch_mode: "在加密和解密之间切换",
    options: "选项",
    suggest: "建议",
    strength: ["弱", "一般", "良好", "强"],
    done: "完成",
    full_view: "完整视图",
    compact_view: "简洁视图",
    and_more: "等 {n} 项",
    binary: "二进制",
    armored: "ASCII 文本",
    items: "项目",
    recent: "最近",
    no_history: "完成的任务会显示在这里。",
    clear_history: "清除记录",
    enc_by_pass: "密码加密",
    enc_by_key: "公钥加密",
    dec_by_pass: "密码解密",
    dec_by_key: "私钥解密",
    export_public: "导出公钥…",
    warn_title: "请严密保护你的私钥",
    warn_body: "私钥是解密的唯一凭证。一旦丢失，用对应公钥加密过的文件将永远无法解密；一旦泄露，任何拿到它的人都能解密这些文件，它们的安全也就无从保证。请将它存放在安全的位置，切勿发送给他人。",
    warn_ok: "我已了解，继续导出",
    app_name: "岁密匣",
};

pub const ZH_HANT: Strings = Strings {
    drop_title: "拖入以加密或解密",
    tab_encrypt: "加密",
    tab_decrypt: "解密",
    tab_keys: "金鑰",
    toggle_theme: "切換淺色 / 深色主題",

    choose_files: "選擇檔案…",
    choose_folder: "選擇資料夾…",
    drop_sub: "檔案和資料夾會被加密，.age 檔案會被解密。",
    add_files: "新增檔案",
    add_folder: "新增資料夾",
    clear: "清除",
    remove: "移除",
    folder_will_pack: "資料夾 · 加密前將封裝為 {}",

    passphrase: "密碼",
    confirm_passphrase: "確認密碼",
    public_keys: "公鑰",
    recipients_placeholder: "每行一個：age1pq1…、age1… 或 ssh-ed25519 …",
    private_key: "私鑰",
    identity_placeholder: "貼上 AGE-SECRET-KEY-… 或載入金鑰檔案",
    load_from_file: "從檔案載入…",

    folder_format: "資料夾封裝格式",
    armor: "ASCII 封裝（文字格式，檔案較大）",
    auto_extract: "自動解壓縮資料夾",
    output_folder: "輸出位置",
    same_as_source: "與來源相同的資料夾",
    choose: "選擇…",
    reset: "重設",

    encrypt: "加密",
    decrypt: "解密",
    cancel: "取消",
    stage_compressing: "正在壓縮",
    stage_encrypting: "正在加密",
    stage_decrypting: "正在解密",
    stage_extracting: "正在解壓縮",
    results: "結果",
    show_in_folder: "在資料夾中顯示",
    summary: "成功 {ok} 個，失敗 {fail} 個",

    err_no_items: "請先新增至少一個檔案或資料夾。",
    err_pass_empty: "請輸入密碼。",
    err_pass_mismatch: "兩次輸入的密碼不一致。",
    err_no_identity: "請先提供私鑰。",
    err_no_recipients: "請至少新增一個公鑰。",
    err_wrong_key: "密碼或金鑰錯誤，或檔案已遭竄改。",
    err_needs_passphrase: "此檔案是以密碼加密的。",
    err_needs_identity: "此檔案是以公鑰加密的，請使用私鑰解密。",
    err_cancelled: "已取消",

    keys_intro: "將公鑰分享給需要傳送加密檔案給你的人。請妥善保管私鑰：任何取得它的人都能解密這些檔案。",
    generate: "產生新金鑰對",
    post_quantum: "抗量子金鑰（建議）",
    pq_hint: "抗量子金鑰需要 age 1.3 或更新版本。關閉此選項可相容舊版 age 工具。",
    public_key: "公鑰：可以分享",
    secret_key: "私鑰：務必保密",
    copy: "複製",
    copied: "已複製到剪貼簿",
    save_key: "匯出私鑰…",
    saved_to: "已儲存至 {}",
    use_for_encrypt: "用於加密",
    use_for_decrypt: "用於解密",

    will_encrypt: "將加密",
    will_decrypt: "將解密",
    switch_mode: "在加密與解密之間切換",
    options: "選項",
    suggest: "建議",
    strength: ["弱", "普通", "良好", "強"],
    done: "完成",
    full_view: "完整檢視",
    compact_view: "簡潔檢視",
    and_more: "等 {n} 項",
    binary: "二進位",
    armored: "ASCII 文字",
    items: "項目",
    recent: "最近",
    no_history: "完成的工作會顯示在這裡。",
    clear_history: "清除記錄",
    enc_by_pass: "密碼加密",
    enc_by_key: "公鑰加密",
    dec_by_pass: "密碼解密",
    dec_by_key: "私鑰解密",
    export_public: "匯出公鑰…",
    warn_title: "請嚴密保護你的私鑰",
    warn_body: "私鑰是解密的唯一憑證。一旦遺失，以對應公鑰加密過的檔案將永遠無法解密；一旦外洩，任何取得它的人都能解密這些檔案，其安全也就無從保證。請將它存放在安全的位置，切勿傳送給他人。",
    warn_ok: "我已了解，繼續匯出",
    app_name: "歲密匣",
};

pub const JA: Strings = Strings {
    drop_title: "ドロップして暗号化・復号",
    tab_encrypt: "暗号化",
    tab_decrypt: "復号",
    tab_keys: "鍵",
    toggle_theme: "ライト / ダークテーマを切り替え",

    choose_files: "ファイルを選択…",
    choose_folder: "フォルダーを選択…",
    drop_sub: "ファイルとフォルダーは暗号化され、.age ファイルは復号されます。",
    add_files: "ファイルを追加",
    add_folder: "フォルダーを追加",
    clear: "クリア",
    remove: "削除",
    folder_will_pack: "フォルダー · 暗号化の前に {} にまとめます",

    passphrase: "パスフレーズ",
    confirm_passphrase: "パスフレーズ（確認）",
    public_keys: "公開鍵",
    recipients_placeholder: "1 行に 1 つ：age1pq1…、age1…、ssh-ed25519 …",
    private_key: "秘密鍵",
    identity_placeholder: "AGE-SECRET-KEY-… を貼り付けるか鍵ファイルを読み込む",
    load_from_file: "ファイルから読み込む…",

    folder_format: "フォルダーのアーカイブ形式",
    armor: "ASCII アーマー（テキスト形式・サイズ増）",
    auto_extract: "フォルダーを自動で展開",
    output_folder: "出力先",
    same_as_source: "元のファイルと同じフォルダー",
    choose: "選択…",
    reset: "リセット",

    encrypt: "暗号化",
    decrypt: "復号",
    cancel: "キャンセル",
    stage_compressing: "圧縮中",
    stage_encrypting: "暗号化中",
    stage_decrypting: "復号中",
    stage_extracting: "展開中",
    results: "結果",
    show_in_folder: "フォルダーで表示",
    summary: "成功 {ok} 件、失敗 {fail} 件",

    err_no_items: "ファイルまたはフォルダーを追加してください。",
    err_pass_empty: "パスフレーズを入力してください。",
    err_pass_mismatch: "パスフレーズが一致しません。",
    err_no_identity: "秘密鍵を指定してください。",
    err_no_recipients: "公開鍵を 1 つ以上追加してください。",
    err_wrong_key: "パスフレーズまたは鍵が違うか、ファイルが改ざんされています。",
    err_needs_passphrase: "このファイルはパスフレーズで暗号化されています。",
    err_needs_identity: "このファイルは公開鍵で暗号化されています。秘密鍵を使ってください。",
    err_cancelled: "キャンセルしました",

    keys_intro: "暗号化したファイルを送ってもらう相手に公開鍵を渡してください。秘密鍵は安全に保管してください。秘密鍵を持つ人は誰でもファイルを復号できます。",
    generate: "新しい鍵ペアを生成",
    post_quantum: "耐量子鍵（推奨）",
    pq_hint: "耐量子鍵の復号には age 1.3 以降が必要です。古い age ツールと互換性を保つにはオフにしてください。",
    public_key: "公開鍵：共有できます",
    secret_key: "秘密鍵：絶対に共有しないでください",
    copy: "コピー",
    copied: "クリップボードにコピーしました",
    save_key: "秘密鍵を書き出す…",
    saved_to: "{} に保存しました",
    use_for_encrypt: "暗号化に使う",
    use_for_decrypt: "復号に使う",

    will_encrypt: "暗号化します",
    will_decrypt: "復号します",
    switch_mode: "暗号化と復号を切り替え",
    options: "オプション",
    suggest: "提案",
    strength: ["弱い", "普通", "良い", "強い"],
    done: "完了",
    full_view: "フル表示",
    compact_view: "コンパクト表示",
    and_more: "ほか {n} 件",
    binary: "バイナリ",
    armored: "ASCII",
    items: "項目",
    recent: "最近",
    no_history: "完了したタスクがここに表示されます。",
    clear_history: "履歴を消去",
    enc_by_pass: "パスワードで暗号化",
    enc_by_key: "公開鍵で暗号化",
    dec_by_pass: "パスワードで復号",
    dec_by_key: "秘密鍵で復号",
    export_public: "公開鍵を書き出す…",
    warn_title: "秘密鍵は厳重に保管してください",
    warn_body: "秘密鍵は、対応する公開鍵で暗号化したファイルを開く唯一の手段です。紛失すると、それらのファイルは二度と復号できません。漏えいすると、入手した人は誰でもそれらを復号でき、ファイルの安全は保証できなくなります。安全な場所に保管し、決して他人に送らないでください。",
    warn_ok: "理解しました。書き出す",
    app_name: "AgeVault",
};

pub const FR: Strings = Strings {
    drop_title: "Déposez pour sceller ou ouvrir",
    tab_encrypt: "Chiffrer",
    tab_decrypt: "Déchiffrer",
    tab_keys: "Clés",
    toggle_theme: "Basculer entre thème clair et sombre",

    choose_files: "Choisir des fichiers…",
    choose_folder: "Choisir un dossier…",
    drop_sub: "Les fichiers et dossiers sont chiffrés, les fichiers .age sont ouverts.",
    add_files: "Ajouter des fichiers",
    add_folder: "Ajouter un dossier",
    clear: "Vider",
    remove: "Retirer",
    folder_will_pack: "Dossier · archivé en {} avant le chiffrement",

    passphrase: "Phrase secrète",
    confirm_passphrase: "Confirmer la phrase secrète",
    public_keys: "Clés publiques",
    recipients_placeholder: "Une par ligne : age1pq1…, age1… ou ssh-ed25519 …",
    private_key: "Clé privée",
    identity_placeholder: "Collez AGE-SECRET-KEY-… ou chargez un fichier de clé",
    load_from_file: "Charger depuis un fichier…",

    folder_format: "Format d’archive des dossiers",
    armor: "Armure ASCII (sortie texte, plus volumineuse)",
    auto_extract: "Décompresser automatiquement les dossiers",
    output_folder: "Dossier de sortie",
    same_as_source: "Même dossier que la source",
    choose: "Choisir…",
    reset: "Réinitialiser",

    encrypt: "Chiffrer",
    decrypt: "Déchiffrer",
    cancel: "Annuler",
    stage_compressing: "Compression",
    stage_encrypting: "Chiffrement",
    stage_decrypting: "Déchiffrement",
    stage_extracting: "Décompression",
    results: "Résultats",
    show_in_folder: "Afficher dans le dossier",
    summary: "{ok} réussi(s), {fail} échec(s)",

    err_no_items: "Ajoutez d’abord au moins un fichier ou un dossier.",
    err_pass_empty: "Saisissez une phrase secrète.",
    err_pass_mismatch: "Les phrases secrètes ne correspondent pas.",
    err_no_identity: "Fournissez d’abord une clé privée.",
    err_no_recipients: "Ajoutez au moins une clé publique.",
    err_wrong_key: "Phrase secrète ou clé incorrecte, ou le fichier a été modifié.",
    err_needs_passphrase: "Ce fichier a été chiffré avec une phrase secrète.",
    err_needs_identity: "Ce fichier a été chiffré pour une clé publique ; utilisez une clé privée.",
    err_cancelled: "Annulé",

    keys_intro: "Donnez votre clé publique aux personnes qui veulent vous envoyer des fichiers chiffrés. Gardez la clé privée en lieu sûr : quiconque la possède peut les déchiffrer.",
    generate: "Générer une nouvelle paire de clés",
    post_quantum: "Clé post-quantique (recommandé)",
    pq_hint: "Les clés post-quantiques nécessitent age 1.3 ou plus récent. Désactivez cette option pour rester compatible avec les anciens outils age.",
    public_key: "Clé publique : à partager",
    secret_key: "Clé privée : à garder secrète",
    copy: "Copier",
    copied: "Copié dans le presse-papiers",
    save_key: "Exporter la clé privée…",
    saved_to: "Enregistré dans {}",
    use_for_encrypt: "Utiliser pour chiffrer",
    use_for_decrypt: "Utiliser pour déchiffrer",

    will_encrypt: "Sera chiffré",
    will_decrypt: "Sera déchiffré",
    switch_mode: "Basculer entre chiffrer et déchiffrer",
    options: "Options",
    suggest: "Suggérer",
    strength: ["Faible", "Moyen", "Bon", "Fort"],
    done: "Terminé",
    full_view: "Vue complète",
    compact_view: "Vue compacte",
    and_more: "et {n} de plus",
    binary: "Binaire",
    armored: "ASCII",
    items: "Éléments",
    recent: "Récents",
    no_history: "Les tâches terminées s’affichent ici.",
    clear_history: "Effacer l’historique",
    enc_by_pass: "Chiffrer avec une phrase secrète",
    enc_by_key: "Chiffrer avec des clés publiques",
    dec_by_pass: "Déchiffrer avec une phrase secrète",
    dec_by_key: "Déchiffrer avec une clé privée",
    export_public: "Exporter la clé publique…",
    warn_title: "Protégez votre clé privée",
    warn_body: "Votre clé privée est le seul moyen d’ouvrir les fichiers chiffrés pour sa clé publique. Si vous la perdez, ces fichiers ne pourront plus jamais être déchiffrés. Si quelqu’un d’autre l’obtient, il pourra tous les déchiffrer et ils ne seront plus en sécurité. Conservez-la en lieu sûr et ne l’envoyez à personne.",
    warn_ok: "J’ai compris, exporter",
    app_name: "AgeVault",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_detection() {
        assert_eq!(Lang::from_locale("zh-CN"), Lang::ZhHans);
        assert_eq!(Lang::from_locale("zh-Hans-SG"), Lang::ZhHans);
        assert_eq!(Lang::from_locale("zh-TW"), Lang::ZhHant);
        assert_eq!(Lang::from_locale("zh-Hant-HK"), Lang::ZhHant);
        assert_eq!(Lang::from_locale("ja-JP"), Lang::Ja);
        assert_eq!(Lang::from_locale("fr_CA"), Lang::Fr);
        assert_eq!(Lang::from_locale("de-DE"), Lang::En);
    }

    #[test]
    fn names_round_trip() {
        for l in Lang::ALL {
            assert_eq!(Lang::from_native_name(l.native_name()), Some(l));
        }
    }
}
