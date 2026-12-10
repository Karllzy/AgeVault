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
    pub tagline: &'static str,
    pub tab_encrypt: &'static str,
    pub tab_decrypt: &'static str,
    pub tab_keys: &'static str,
    pub toggle_theme: &'static str,

    pub drop_hint: &'static str,
    pub drop_hint_decrypt: &'static str,
    pub drop_sub: &'static str,
    pub add_files: &'static str,
    pub add_folder: &'static str,
    pub clear: &'static str,
    pub remove: &'static str,
    /// `{}` is replaced by the archive format, e.g. "ZIP".
    pub folder_will_pack: &'static str,

    pub method: &'static str,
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
}

pub const EN: Strings = Strings {
    tagline: "Modern file encryption, powered by age",
    tab_encrypt: "Encrypt",
    tab_decrypt: "Decrypt",
    tab_keys: "Keys",
    toggle_theme: "Toggle light / dark theme",

    drop_hint: "Drop files or folders here",
    drop_hint_decrypt: "Drop .age files here",
    drop_sub: "or use the buttons below",
    add_files: "Add files",
    add_folder: "Add folder",
    clear: "Clear",
    remove: "Remove",
    folder_will_pack: "Folder · packed as {} before encryption",

    method: "Method",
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
    save_key: "Save private key…",
    saved_to: "Saved to {}",
    use_for_encrypt: "Use for encryption",
    use_for_decrypt: "Use for decryption",
};

pub const ZH_HANS: Strings = Strings {
    tagline: "基于 age 的现代文件加密工具",
    tab_encrypt: "加密",
    tab_decrypt: "解密",
    tab_keys: "密钥",
    toggle_theme: "切换浅色 / 深色主题",

    drop_hint: "将文件或文件夹拖放到这里",
    drop_hint_decrypt: "将 .age 文件拖放到这里",
    drop_sub: "或使用下方按钮添加",
    add_files: "添加文件",
    add_folder: "添加文件夹",
    clear: "清空",
    remove: "移除",
    folder_will_pack: "文件夹 · 加密前将打包为 {}",

    method: "方式",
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
    save_key: "保存私钥…",
    saved_to: "已保存到 {}",
    use_for_encrypt: "用于加密",
    use_for_decrypt: "用于解密",
};

pub const ZH_HANT: Strings = Strings {
    tagline: "基於 age 的現代檔案加密工具",
    tab_encrypt: "加密",
    tab_decrypt: "解密",
    tab_keys: "金鑰",
    toggle_theme: "切換淺色 / 深色主題",

    drop_hint: "將檔案或資料夾拖放到這裡",
    drop_hint_decrypt: "將 .age 檔案拖放到這裡",
    drop_sub: "或使用下方按鈕新增",
    add_files: "新增檔案",
    add_folder: "新增資料夾",
    clear: "清除",
    remove: "移除",
    folder_will_pack: "資料夾 · 加密前將封裝為 {}",

    method: "方式",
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
    save_key: "儲存私鑰…",
    saved_to: "已儲存至 {}",
    use_for_encrypt: "用於加密",
    use_for_decrypt: "用於解密",
};

pub const JA: Strings = Strings {
    tagline: "age によるモダンなファイル暗号化",
    tab_encrypt: "暗号化",
    tab_decrypt: "復号",
    tab_keys: "鍵",
    toggle_theme: "ライト / ダークテーマを切り替え",

    drop_hint: "ファイルやフォルダーをここにドロップ",
    drop_hint_decrypt: ".age ファイルをここにドロップ",
    drop_sub: "または下のボタンから追加",
    add_files: "ファイルを追加",
    add_folder: "フォルダーを追加",
    clear: "クリア",
    remove: "削除",
    folder_will_pack: "フォルダー · 暗号化の前に {} にまとめます",

    method: "方式",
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
    save_key: "秘密鍵を保存…",
    saved_to: "{} に保存しました",
    use_for_encrypt: "暗号化に使う",
    use_for_decrypt: "復号に使う",
};

pub const FR: Strings = Strings {
    tagline: "Chiffrement de fichiers moderne, propulsé par age",
    tab_encrypt: "Chiffrer",
    tab_decrypt: "Déchiffrer",
    tab_keys: "Clés",
    toggle_theme: "Basculer entre thème clair et sombre",

    drop_hint: "Déposez des fichiers ou des dossiers ici",
    drop_hint_decrypt: "Déposez des fichiers .age ici",
    drop_sub: "ou utilisez les boutons ci-dessous",
    add_files: "Ajouter des fichiers",
    add_folder: "Ajouter un dossier",
    clear: "Vider",
    remove: "Retirer",
    folder_will_pack: "Dossier · archivé en {} avant le chiffrement",

    method: "Méthode",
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
    save_key: "Enregistrer la clé privée…",
    saved_to: "Enregistré dans {}",
    use_for_encrypt: "Utiliser pour chiffrer",
    use_for_decrypt: "Utiliser pour déchiffrer",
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
