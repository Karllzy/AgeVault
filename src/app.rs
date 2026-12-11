//! The main window.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use age::secrecy::{ExposeSecret, SecretString};
use gpui_kit::component::{
    ActiveTheme as _, IndexPath, Sizable as _, TitleBar, WindowExt as _, h_flex,
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    notification::Notification,
    select::{Select, SelectEvent, SelectState},
    switch::Switch,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::i18n::{self, Lang, t};
use crate::keys::{KeyInfo, Keys};
use crate::settings::{HistoryEntry, Settings};
use crate::ui::{
    self, Glyph, Pal, chip, group, icon_btn, labeled_row, pill, row, section_label, segmented,
};
use agevault_core::archive::ArchiveFormat;
use agevault_core::crypto::{self, DecryptKey, EncryptKey};
use agevault_core::jobs::{self, DecryptHint, DecryptOptions, EncryptOptions, Outcome, Stage};
use agevault_core::passphrase;

/// Window sizes of the two layouts.
pub const COMPACT_SIZE: (f32, f32) = (580., 620.);
pub const FULL_SIZE: (f32, f32) = (920., 680.);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Encrypt,
    Decrypt,
}

enum JobSpec {
    Encrypt(EncryptOptions),
    Decrypt(DecryptOptions),
}

struct RunningJob {
    target: Target,
    progress: Arc<jobs::Progress>,
    index: Arc<AtomicUsize>,
    names: Vec<String>,
    /// Public keys to remember if the job succeeds.
    remember: Option<String>,
}

struct ResultLine {
    ok: bool,
    name: String,
    message: String,
    output: Option<PathBuf>,
}

type LangSelect = SelectState<Vec<&'static str>>;

/// What happens to the public key once the "back up first" question is answered.
#[derive(Clone, Copy)]
enum PublicAction {
    Copy,
    Export,
}

enum Dialog {
    /// "Keep your private key safe", before a private key is exported. `then` is the
    /// public-key action that asked for the backup, done once it is saved.
    Export {
        public: String,
        then: Option<PublicAction>,
    },
    /// "Back up the private key first?", the first time a key without a backup goes out.
    ShareFirst {
        public: String,
        action: PublicAction,
    },
    Delete {
        public: String,
    },
}

pub struct AgeVault {
    settings: Settings,
    /// 0 = encrypt, 1 = decrypt, 2 = keys (full view only).
    tab: usize,
    lang_select: Entity<LangSelect>,
    /// Compact view: the options group is unfolded.
    show_options: bool,
    /// Compact view: the dropped items are listed one by one.
    show_list: bool,

    enc_items: Vec<PathBuf>,
    /// 0 = passphrase, 1 = public keys
    enc_mode: usize,
    enc_pass: Entity<InputState>,
    enc_pass2: Entity<InputState>,
    enc_recipients: Entity<TextareaState>,
    enc_output: Option<PathBuf>,

    dec_items: Vec<PathBuf>,
    /// 0 = passphrase, 1 = private key
    dec_mode: usize,
    dec_pass: Entity<InputState>,
    dec_identity: Entity<TextareaState>,
    dec_output: Option<PathBuf>,

    /// Key pairs made in AgeVault; the first is the current one.
    keys: Keys,
    /// A dialog over the window, if one is open.
    dialog: Option<Dialog>,
    /// The glass switch slides from `mode_from[side]`; `mode_seq` restarts its animation.
    mode_from: [usize; 2],
    mode_seq: usize,

    job: Option<RunningJob>,
    results: Vec<ResultLine>,
    results_target: Target,
    /// The public keys the last results were encrypted to.
    results_keys: Vec<String>,
    _subscriptions: Vec<Subscription>,
}

impl AgeVault {
    pub fn new(settings: Settings, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let s = t();
        let keys = Keys::load(&settings.keys);
        let enc_pass = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(s.passphrase)
        });
        let enc_pass2 = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(s.confirm_passphrase)
        });
        let enc_recipients = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder(s.recipients_placeholder)
        });
        // The public keys that worked last time are filled in again.
        if !settings.recipients.is_empty() {
            enc_recipients.update(cx, |st, cx| {
                st.set_value(settings.recipients.clone(), window, cx)
            });
        }
        let (enc_mode, dec_mode) = (settings.enc_mode.min(1), settings.dec_mode.min(1));
        let dec_pass = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(s.passphrase)
        });
        let dec_identity = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 6)
                .placeholder(s.identity_placeholder)
        });

        let names: Vec<&'static str> = Lang::ALL.iter().map(|l| l.native_name()).collect();
        let current = Lang::ALL
            .iter()
            .position(|l| *l == i18n::lang())
            .unwrap_or(0);
        let lang_select = cx
            .new(|cx| SelectState::new(names, Some(IndexPath::default().row(current)), window, cx));
        let sub = cx.subscribe_in(
            &lang_select,
            window,
            |this, _, event: &SelectEvent<Vec<&'static str>>, window, cx| {
                if let SelectEvent::Confirm(Some(name)) = event
                    && let Some(lang) = Lang::from_native_name(name)
                {
                    this.set_language(lang, window, cx);
                }
            },
        );

        let mut subs = vec![sub];
        // Repaint as the user types, so the strength meter follows; Enter starts the job.
        for (input, target) in [
            (&enc_pass, Target::Encrypt),
            (&enc_pass2, Target::Encrypt),
            (&dec_pass, Target::Decrypt),
        ] {
            subs.push(cx.subscribe_in(
                input,
                window,
                move |this, _, event: &InputEvent, window, cx| match event {
                    InputEvent::Change => cx.notify(),
                    InputEvent::PressEnter { .. } => this.start(target, window, cx),
                    _ => {}
                },
            ));
        }

        Self {
            settings,
            tab: 0,
            lang_select,
            show_options: false,
            show_list: false,
            enc_items: Vec::new(),
            enc_mode,
            enc_pass,
            enc_pass2,
            enc_recipients,
            enc_output: None,
            dec_items: Vec::new(),
            dec_mode,
            dec_pass,
            dec_identity,
            dec_output: None,
            keys,
            dialog: None,
            mode_from: [enc_mode, dec_mode],
            mode_seq: 0,
            job: None,
            results: Vec::new(),
            results_target: Target::Encrypt,
            results_keys: Vec::new(),
            _subscriptions: subs,
        }
    }

    /// The side the compact view works on.
    fn target(&self) -> Target {
        if self.tab == 1 {
            Target::Decrypt
        } else {
            Target::Encrypt
        }
    }

    fn items(&self, target: Target) -> &Vec<PathBuf> {
        match target {
            Target::Encrypt => &self.enc_items,
            Target::Decrypt => &self.dec_items,
        }
    }

    fn start(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        match target {
            Target::Encrypt => self.start_encrypt(window, cx),
            Target::Decrypt => self.start_decrypt(window, cx),
        }
    }

    fn set_advanced(&mut self, advanced: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.advanced = advanced;
        self.settings.save();
        if !advanced && self.tab == 2 {
            self.tab = 0;
        }
        let (w, h) = if advanced { FULL_SIZE } else { COMPACT_SIZE };
        window.resize(size(px(w), px(h)));
        cx.notify();
    }

    /// Compact view: `.age` files are opened, anything else is sealed.
    fn drop_auto(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if self.job.is_some() || paths.is_empty() {
            return;
        }
        let all_age = paths.iter().all(|p| p.is_file() && is_age(p));
        let target = if all_age {
            Target::Decrypt
        } else {
            Target::Encrypt
        };
        self.tab = target as usize;
        self.results.clear();
        self.add_items(target, paths);
        cx.notify();
    }

    /// Queues paths given at launch, routed like a drop.
    pub fn open_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.drop_auto(paths, cx);
    }

    /// Moves the queued items to the other side ("Will encrypt" ⇄ "Will decrypt").
    fn switch_target(&mut self, cx: &mut Context<Self>) {
        let from = self.target();
        let to = match from {
            Target::Encrypt => Target::Decrypt,
            Target::Decrypt => Target::Encrypt,
        };
        let moved = std::mem::take(self.items_mut(from));
        self.add_items(to, moved);
        self.tab = to as usize;
        self.results.clear();
        cx.notify();
    }

    /// Picks a side's key method (its sub-page) and remembers it.
    fn set_mode(&mut self, target: Target, mode: usize) {
        self.mode_from[target as usize] = match target {
            Target::Encrypt => self.enc_mode,
            Target::Decrypt => self.dec_mode,
        };
        self.mode_seq += 1;
        match target {
            Target::Encrypt => {
                self.enc_mode = mode;
                self.settings.enc_mode = mode;
            }
            Target::Decrypt => {
                self.dec_mode = mode;
                self.settings.dec_mode = mode;
            }
        }
        self.settings.save();
    }

    fn suggest(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pass = passphrase::suggest_passphrase();
        for input in [&self.enc_pass, &self.enc_pass2] {
            input.update(cx, |st, cx| {
                st.set_value(pass.clone(), window, cx);
                st.set_masked(false, window, cx);
            });
        }
        cx.write_to_clipboard(ClipboardItem::new_string(pass));
        window.push_notification(Notification::success(t().copied), cx);
        cx.notify();
    }

    fn clear_passphrases(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [&self.enc_pass, &self.enc_pass2, &self.dec_pass] {
            input.update(cx, |st, cx| {
                st.set_value("", window, cx);
                st.set_masked(true, window, cx);
            });
        }
    }

    // ---------------------------------------------------------------- settings

    fn set_language(&mut self, lang: Lang, window: &mut Window, cx: &mut Context<Self>) {
        i18n::set_lang(lang);
        self.settings.lang = Some(lang);
        self.settings.save();
        let s = t();
        for (input, text) in [
            (&self.enc_pass, s.passphrase),
            (&self.enc_pass2, s.confirm_passphrase),
            (&self.dec_pass, s.passphrase),
        ] {
            input.update(cx, |st, cx| st.set_placeholder(text, window, cx));
        }
        self.enc_recipients.update(cx, |st, cx| {
            st.set_placeholder(s.recipients_placeholder, window, cx)
        });
        self.dec_identity.update(cx, |st, cx| {
            st.set_placeholder(s.identity_placeholder, window, cx)
        });
        cx.notify();
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let dark = !cx.theme().mode.is_dark();
        ui::apply_theme(dark, cx);
        self.settings.dark = Some(dark);
        self.settings.save();
        cx.notify();
    }

    // ---------------------------------------------------------------- inputs

    fn items_mut(&mut self, target: Target) -> &mut Vec<PathBuf> {
        match target {
            Target::Encrypt => &mut self.enc_items,
            Target::Decrypt => &mut self.dec_items,
        }
    }

    fn add_items(&mut self, target: Target, paths: impl IntoIterator<Item = PathBuf>) {
        let list = self.items_mut(target);
        for p in paths {
            if !list.contains(&p) {
                list.push(p);
            }
        }
    }

    fn pick_items(
        &mut self,
        target: Target,
        directories: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: !directories,
            directories,
            multiple: true,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                this.update(cx, |this, cx| {
                    this.add_items(target, paths);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn pick_output(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(mut paths))) = rx.await
                && let Some(dir) = paths.pop()
            {
                this.update(cx, |this, cx| {
                    match target {
                        Target::Encrypt => this.enc_output = Some(dir),
                        Target::Decrypt => this.dec_output = Some(dir),
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// Lets the user pick a text file and appends its contents to `area`.
    fn load_text_into(
        &mut self,
        area: Entity<TextareaState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = rx.await else {
                return;
            };
            let Some(path) = paths.pop() else { return };
            let result = std::fs::read_to_string(&path);
            this.update_in(cx, |_, window, cx| match result {
                Ok(text) => append_text(&area, &text, window, cx),
                Err(e) => window.push_notification(Notification::error(e.to_string()), cx),
            })
            .ok();
        })
        .detach();
    }

    // ---------------------------------------------------------------- jobs

    fn error(&self, message: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
        window.push_notification(Notification::error(message), cx);
    }

    fn start_encrypt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let s = t();
        if self.enc_items.is_empty() {
            return self.error(s.err_no_items, window, cx);
        }
        let mut remember = None;
        let key = if self.enc_mode == 0 {
            let p = self.enc_pass.read(cx).value().to_string();
            let p2 = self.enc_pass2.read(cx).value().to_string();
            if p.is_empty() {
                return self.error(s.err_pass_empty, window, cx);
            }
            if p != p2 {
                return self.error(s.err_pass_mismatch, window, cx);
            }
            EncryptKey::Passphrase(SecretString::from(p))
        } else {
            let text = self.enc_recipients.read(cx).value().to_string();
            if text.trim().is_empty() {
                return self.error(s.err_no_recipients, window, cx);
            }
            match crypto::parse_recipients(&text) {
                Ok(r) => {
                    remember = Some(text.trim().to_string());
                    EncryptKey::Recipients(r)
                }
                Err(e) => return self.error(format!("{e}"), window, cx),
            }
        };
        let opts = EncryptOptions {
            key,
            armor: self.settings.armor,
            format: self.settings.format,
            output_dir: self.enc_output.clone(),
        };
        self.run(
            Target::Encrypt,
            self.enc_items.clone(),
            JobSpec::Encrypt(opts),
            window,
            cx,
        );
        if let Some(job) = self.job.as_mut() {
            job.remember = remember;
        }
    }

    fn start_decrypt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let s = t();
        if self.dec_items.is_empty() {
            return self.error(s.err_no_items, window, cx);
        }
        let key = if self.dec_mode == 0 {
            let p = self.dec_pass.read(cx).value().to_string();
            if p.is_empty() {
                return self.error(s.err_pass_empty, window, cx);
            }
            DecryptKey::Passphrase(SecretString::from(p))
        } else {
            let text = self.dec_identity.read(cx).value().to_string();
            if text.trim().is_empty() {
                return self.error(s.err_no_identity, window, cx);
            }
            match crypto::load_identities_from_text(&text) {
                Ok(ids) => DecryptKey::Identities(ids),
                Err(e) => return self.error(format!("{e}"), window, cx),
            }
        };
        let opts = DecryptOptions {
            key,
            auto_extract: self.settings.auto_extract,
            output_dir: self.dec_output.clone(),
        };
        self.run(
            Target::Decrypt,
            self.dec_items.clone(),
            JobSpec::Decrypt(opts),
            window,
            cx,
        );
    }

    fn run(
        &mut self,
        target: Target,
        items: Vec<PathBuf>,
        spec: JobSpec,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.job.is_some() {
            return;
        }
        let progress = Arc::new(jobs::Progress::default());
        let index = Arc::new(AtomicUsize::new(0));
        let finished = Arc::new(AtomicBool::new(false));
        self.job = Some(RunningJob {
            target,
            progress: progress.clone(),
            index: index.clone(),
            names: items.iter().map(|p| display_name(p)).collect(),
            remember: None,
        });
        self.results.clear();
        self.results_target = target;

        let worker = cx.background_spawn({
            let finished = finished.clone();
            async move {
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.into_iter().enumerate() {
                    index.store(i, Ordering::Relaxed);
                    let result = if progress.cancelled.load(Ordering::Relaxed) {
                        Err(anyhow::Error::new(DecryptHint::Cancelled))
                    } else {
                        match &spec {
                            JobSpec::Encrypt(o) => jobs::encrypt_path(&item, o, &progress),
                            JobSpec::Decrypt(o) => jobs::decrypt_path(&item, o, &progress),
                        }
                    };
                    out.push((item, result));
                }
                finished.store(true, Ordering::Release);
                out
            }
        });

        cx.spawn_in(window, async move |this, cx| {
            // Repaint regularly so the progress bar moves.
            while !finished.load(Ordering::Acquire) {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
            let results = worker.await;
            this.update_in(cx, |this, window, cx| this.finish(results, window, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    fn finish(
        &mut self,
        results: Vec<(PathBuf, anyhow::Result<Outcome>)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(job) = self.job.take() else { return };
        let (mut ok, mut fail) = (0, 0);
        let mut succeeded = Vec::new();
        self.results = results
            .into_iter()
            .map(|(src, result)| match result {
                Ok(outcome) => {
                    ok += 1;
                    succeeded.push(src.clone());
                    ResultLine {
                        ok: true,
                        name: display_name(&src),
                        message: format!(
                            "→ {}{}",
                            display_name(&outcome.output),
                            if outcome.is_dir {
                                std::path::MAIN_SEPARATOR_STR
                            } else {
                                ""
                            }
                        ),
                        output: Some(outcome.output),
                    }
                }
                Err(e) => {
                    fail += 1;
                    ResultLine {
                        ok: false,
                        name: display_name(&src),
                        message: describe_error(&e),
                        output: None,
                    }
                }
            })
            .collect();
        // Finished items leave the queue so they are not processed twice.
        self.items_mut(job.target)
            .retain(|p| !succeeded.contains(p));

        // Remember what was done, and the public keys that worked.
        let at = ::time::OffsetDateTime::now_utc().unix_timestamp();
        let encrypt = job.target == Target::Encrypt;
        self.results_keys = job
            .remember
            .iter()
            .flat_map(|text| text.lines())
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(String::from)
            .collect();
        self.settings
            .record(self.results.iter().map(|r| HistoryEntry {
                at,
                encrypt,
                ok: r.ok,
                name: r.name.clone(),
                output: r.output.clone(),
            }));
        if ok > 0
            && let Some(keys) = job.remember
        {
            self.settings.recipients = keys;
        }
        self.settings.save();

        let summary = t()
            .summary
            .replace("{ok}", &ok.to_string())
            .replace("{fail}", &fail.to_string());
        if fail == 0 {
            // Don't leave a passphrase sitting in the window once it has been used.
            self.clear_passphrases(window, cx);
        }
        let note = if fail == 0 {
            Notification::success(summary)
        } else {
            Notification::warning(summary)
        };
        window.push_notification(note, cx);
        cx.notify();
    }

    // ---------------------------------------------------------------- keys

    /// Writes the saved keys' public halves to the settings file.
    fn persist_keys(&mut self) {
        self.settings.keys = self.keys.infos();
        self.settings.save();
    }

    fn generate_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self
            .keys
            .generate(self.settings.post_quantum, now_utc())
            .is_err()
        {
            window.push_notification(Notification::error(t().key_save_failed), cx);
        }
        self.persist_keys();
        cx.notify();
    }

    fn use_key(&mut self, public: &str, cx: &mut Context<Self>) {
        self.keys.make_current(public);
        self.persist_keys();
        cx.notify();
    }

    fn delete_key(&mut self, public: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(e) = self.keys.delete(public) {
            window.push_notification(Notification::error(e), cx);
        }
        self.persist_keys();
        cx.notify();
    }

    fn mark_backed_up(&mut self, public: &str) {
        if let Some(k) = self.keys.get_mut(public) {
            k.info.backed_up = true;
        }
        self.persist_keys();
    }

    /// Exports a private key. Only called after the warning dialog was confirmed; marks
    /// the key backed up once the file is written, then does `then`.
    fn save_key(
        &mut self,
        public: &str,
        then: Option<PublicAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(k) = self.keys.get(public) else {
            return;
        };
        let contents = k.identity_file();
        let name = format!("age-key-{}.txt", k.info.tail());
        let public = public.to_string();
        self.save_text(contents, &name, window, cx, move |this, window, cx| {
            this.mark_backed_up(&public);
            if let Some(action) = then {
                this.do_public(&public, action, window, cx);
            }
        });
    }

    /// Copy or Export of a public key. The first time a key without a backup goes out,
    /// asks to back up its private key first: files encrypted to it need it.
    fn send_public(
        &mut self,
        public: &str,
        action: PublicAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(k) = self.keys.get(public)
            && !k.info.backed_up
            && !k.info.share_warned
        {
            self.dialog = Some(Dialog::ShareFirst {
                public: public.to_string(),
                action,
            });
            cx.notify();
            return;
        }
        self.do_public(public, action, window, cx);
    }

    fn do_public(
        &mut self,
        public: &str,
        action: PublicAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            PublicAction::Copy => self.copy(public.to_string(), window, cx),
            PublicAction::Export => {
                let tail = &public[public.len().saturating_sub(6)..];
                let name = format!("age-public-key-{tail}.txt");
                self.save_text(format!("{public}\n"), &name, window, cx, |_, _, _| {});
            }
        }
    }

    fn save_text(
        &mut self,
        contents: String,
        file_name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
        on_saved: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let dir = dirs::document_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_default();
        let rx = cx.prompt_for_new_path(&dir, Some(file_name));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else { return };
            let result = std::fs::write(&path, contents);
            this.update_in(cx, |this, window, cx| {
                match result {
                    Ok(()) => {
                        window.push_notification(
                            Notification::success(
                                t().saved_to.replace("{}", &path.display().to_string()),
                            ),
                            cx,
                        );
                        on_saved(this, window, cx);
                    }
                    Err(e) => window.push_notification(Notification::error(e.to_string()), cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn copy(&self, text: String, window: &mut Window, cx: &mut App) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        window.push_notification(Notification::success(t().copied), cx);
    }
}

fn append_text(area: &Entity<TextareaState>, text: &str, window: &mut Window, cx: &mut App) {
    area.update(cx, |st, cx| {
        let mut value = st.value().to_string();
        if !value.is_empty() && !value.ends_with('\n') {
            value.push('\n');
        }
        value.push_str(text.trim_end());
        st.set_value(value, window, cx);
    });
}

fn display_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

fn describe_error(e: &anyhow::Error) -> String {
    let s = t();
    match e.downcast_ref::<DecryptHint>() {
        Some(DecryptHint::WrongKey) => s.err_wrong_key.into(),
        Some(DecryptHint::NeedsPassphrase) => s.err_needs_passphrase.into(),
        Some(DecryptHint::NeedsIdentity) => s.err_needs_identity.into(),
        Some(DecryptHint::Cancelled) => s.err_cancelled.into(),
        None => format!("{e:#}"),
    }
}

fn now_utc() -> String {
    let t = ::time::OffsetDateTime::now_utc();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        t.year(),
        t.month() as u8,
        t.day(),
        t.hour(),
        t.minute(),
        t.second()
    )
}

/// Shortens a long key for display, e.g. `age1pq1qzjl…9wnk`. Copy keeps the full key.
fn abbreviate(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    if chars.len() <= 72 {
        return key.to_string();
    }
    let head: String = chars[..48].iter().collect();
    let tail: String = chars[chars.len() - 16..].iter().collect();
    format!("{head}…{tail}")
}

fn is_age(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("age"))
}

fn item_glyph(path: &Path) -> Glyph {
    if path.is_dir() {
        Glyph::Folder
    } else if is_age(path) {
        Glyph::FileAge
    } else {
        Glyph::File
    }
}

// -------------------------------------------------------------------- rendering

fn text(size: f32, color: Hsla) -> Div {
    div().text_size(px(size)).text_color(color)
}

fn one_line(el: Div) -> Div {
    el.min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
}

impl AgeVault {
    fn render_title_bar(&self, p: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let advanced = self.settings.advanced;
        TitleBar::new().child(
            h_flex()
                .w_full()
                .pr_2()
                .justify_between()
                .child(
                    h_flex().gap(px(8.)).child(ui::app_icon(px(16.))).child(
                        text(12., p.ink2)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(s.app_name),
                    ),
                )
                .child(
                    // `occlude` keeps these controls clickable: without it Windows treats
                    // the whole title bar as a window-drag area.
                    h_flex()
                        .occlude()
                        .gap(px(2.))
                        .child(Glyph::Language.icon().size(px(14.)).text_color(p.ink3))
                        .child(
                            div()
                                .w(px(108.))
                                .child(Select::new(&self.lang_select).small().appearance(false)),
                        )
                        .child(
                            icon_btn("theme", if p.dark { Glyph::Light } else { Glyph::Dark })
                                .tip(s.toggle_theme)
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
                        )
                        .child(
                            icon_btn(
                                "view",
                                if advanced {
                                    Glyph::Compact
                                } else {
                                    Glyph::Sidebar
                                },
                            )
                            .tip(if advanced {
                                s.compact_view
                            } else {
                                s.full_view
                            })
                            .on_click(cx.listener(
                                move |this, _, window, cx| this.set_advanced(!advanced, window, cx),
                            )),
                        ),
                ),
        )
    }

    // ---------------------------------------------------------------- shared pieces

    /// The two pages of a side, e.g. "Encrypt with passphrase" and "Encrypt with public
    /// keys": a full-width version of the segmented control used in Options, whose
    /// raised tile slides to the chosen side.
    fn render_method_tabs(
        &self,
        target: Target,
        p: Pal,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let s = t();
        let (mode, tabs) = match target {
            Target::Encrypt => (
                self.enc_mode,
                [
                    (Glyph::Password, s.enc_by_pass),
                    (Glyph::People, s.enc_by_key),
                ],
            ),
            Target::Decrypt => (
                self.dec_mode,
                [(Glyph::Password, s.dec_by_pass), (Glyph::Key, s.dec_by_key)],
            ),
        };
        let from = self.mode_from[target as usize];

        // Same raised tile as `ui::Segmented`.
        let tile = div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(relative(0.5))
            .rounded(px(8.))
            .bg(p.raised)
            .shadow_xs()
            .with_animation(
                ("method-tile", target as usize * 1_000_000 + self.mode_seq),
                Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
                move |el, t| {
                    let (a, b) = (from as f32 * 0.5, mode as f32 * 0.5);
                    el.left(relative(a + (b - a) * t))
                },
            );

        let labels = h_flex().absolute().top_0().left_0().size_full().children(
            tabs.into_iter().enumerate().map(|(i, (glyph, label))| {
                let on = i == mode;
                h_flex()
                    .id(("method-tab", i))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .px(px(10.))
                    .gap(px(7.))
                    .justify_center()
                    .text_color(if on { p.ink } else { p.ink2 })
                    .when(!on, |el| {
                        el.cursor_pointer()
                            .hover(move |st| st.text_color(p.ink))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_mode(target, i);
                                cx.notify();
                            }))
                    })
                    .child(glyph.icon().size(px(15.)))
                    .child(
                        one_line(div().text_size(px(13.)))
                            .font_weight(if on {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .child(label),
                    )
            }),
        );

        div()
            .w_full()
            .h(px(36.))
            .p(px(3.))
            .rounded(px(10.))
            .bg(p.fill)
            .child(div().relative().size_full().child(tile).child(labels))
    }

    /// The key fields: passphrase(s), public keys or private key.
    fn render_key_fields(&self, target: Target, p: Pal, cx: &mut Context<Self>) -> Div {
        let s = t();
        let mode = match target {
            Target::Encrypt => self.enc_mode,
            Target::Decrypt => self.dec_mode,
        };
        let label = match (target, mode) {
            (_, 0) => s.passphrase,
            (Target::Encrypt, _) => s.public_keys,
            (Target::Decrypt, _) => s.private_key,
        };
        let area = match target {
            Target::Encrypt => self.enc_recipients.clone(),
            Target::Decrypt => self.dec_identity.clone(),
        };
        let header = h_flex()
            .h(px(24.))
            .justify_between()
            .child(
                text(12., p.ink2)
                    .px(px(2.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label),
            )
            .when(mode == 1, |el| {
                el.child(
                    pill(("load", target as usize), s.load_from_file)
                        .plain()
                        .glyph(Glyph::OpenFolder)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.load_text_into(area.clone(), window, cx)
                        })),
                )
            });
        let field = v_flex().gap(px(8.)).child(header);
        if mode == 0 {
            return match target {
                Target::Encrypt => {
                    field
                        .child(Input::new(&self.enc_pass).large().mask_toggle().suffix(
                            pill("suggest", s.suggest).plain().on_click(
                                cx.listener(|this, _, window, cx| this.suggest(window, cx)),
                            ),
                        ))
                        .child(Input::new(&self.enc_pass2).large().mask_toggle())
                        .child(self.render_strength(p, cx))
                }
                Target::Decrypt => field.child(Input::new(&self.dec_pass).large().mask_toggle()),
            };
        }
        let area = match target {
            Target::Encrypt => &self.enc_recipients,
            Target::Decrypt => &self.dec_identity,
        };
        field.child(Textarea::new(area))
    }

    fn render_strength(&self, p: Pal, cx: &App) -> impl IntoElement {
        let s = t();
        let pass = self.enc_pass.read(cx).value();
        let level = passphrase::strength(&pass);
        let color = match level {
            Some(0) => p.danger,
            Some(1) => p.warning,
            _ => p.success,
        };
        h_flex()
            .gap(px(8.))
            .px(px(2.))
            .child(h_flex().flex_1().gap(px(4.)).children((0..4).map(|i| {
                div()
                    .flex_1()
                    .h(px(4.))
                    .rounded_full()
                    .bg(if level.is_some_and(|l| i <= l) {
                        color
                    } else {
                        p.fill
                    })
            })))
            .child(
                text(12., color)
                    .min_w(px(28.))
                    .text_right()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(level.map(|l| s.strength[l]).unwrap_or("")),
            )
    }

    fn render_output_control(&self, target: Target, p: Pal, cx: &mut Context<Self>) -> Div {
        let s = t();
        let current = match target {
            Target::Encrypt => self.enc_output.clone(),
            Target::Decrypt => self.dec_output.clone(),
        };
        h_flex()
            .min_w_0()
            .gap(px(4.))
            .child(
                one_line(text(13., p.ink2).max_w(px(240.))).child(match &current {
                    Some(dir) => display_name(dir),
                    None => s.same_as_source.to_string(),
                }),
            )
            .child(
                pill(("choose-out", target as usize), s.choose)
                    .plain()
                    .on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.pick_output(target, window, cx)
                        }),
                    ),
            )
            .when(current.is_some(), |el| {
                el.child(
                    icon_btn(("reset-out", target as usize), Glyph::Close)
                        .size(px(22.))
                        .tip(s.reset)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            match target {
                                Target::Encrypt => this.enc_output = None,
                                Target::Decrypt => this.dec_output = None,
                            }
                            cx.notify();
                        })),
                )
            })
    }

    /// Method, format, armor / unpack and output folder, as a grouped list.
    fn render_options(&self, target: Target, p: Pal, cx: &mut Context<Self>) -> Div {
        let s = t();
        let mut rows = Vec::new();
        match target {
            Target::Encrypt => {
                let format_ix = match self.settings.format {
                    ArchiveFormat::Zip => 0,
                    ArchiveFormat::SevenZ => 1,
                };
                rows.push(
                    labeled_row(
                        s.folder_format,
                        segmented("format", ["ZIP", "7z"], format_ix).on_select(self.on_set(
                            |this, ix| {
                                this.settings.format = if ix == 0 {
                                    ArchiveFormat::Zip
                                } else {
                                    ArchiveFormat::SevenZ
                                };
                                this.settings.save();
                            },
                            cx,
                        )),
                        p,
                    )
                    .into_any_element(),
                );
                rows.push(
                    labeled_row(
                        s.armor,
                        Switch::new("armor")
                            .checked(self.settings.armor)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.settings.armor = *checked;
                                this.settings.save();
                                cx.notify();
                            })),
                        p,
                    )
                    .into_any_element(),
                );
            }
            Target::Decrypt => {
                rows.push(
                    labeled_row(
                        s.auto_extract,
                        Switch::new("auto-extract")
                            .checked(self.settings.auto_extract)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.settings.auto_extract = *checked;
                                this.settings.save();
                                cx.notify();
                            })),
                        p,
                    )
                    .into_any_element(),
                );
            }
        }
        rows.push(
            labeled_row(
                s.output_folder,
                self.render_output_control(target, p, cx),
                p,
            )
            .into_any_element(),
        );
        group(rows, p)
    }

    /// Wraps a state change for a segmented control.
    fn on_set(
        &self,
        f: impl Fn(&mut Self, usize) + 'static,
        cx: &mut Context<Self>,
    ) -> impl Fn(usize, &mut Window, &mut App) + 'static {
        let this = cx.entity().downgrade();
        move |ix, _, cx| {
            this.update(cx, |this, cx| {
                f(this, ix);
                cx.notify();
            })
            .ok();
        }
    }

    /// One-line summary of the folded options, e.g. "ZIP · Binary · Same folder".
    fn options_summary(&self, target: Target) -> String {
        let s = t();
        let out = |dir: &Option<PathBuf>| match dir {
            Some(d) => display_name(d),
            None => s.same_as_source.to_string(),
        };
        match target {
            Target::Encrypt => format!(
                "{} · {} · {}",
                match self.settings.format {
                    ArchiveFormat::Zip => "ZIP",
                    ArchiveFormat::SevenZ => "7z",
                },
                if self.settings.armor {
                    s.armored
                } else {
                    s.binary
                },
                out(&self.enc_output)
            ),
            Target::Decrypt => out(&self.dec_output),
        }
    }

    fn render_progress(&self, job: &RunningJob, p: Pal) -> Div {
        let s = t();
        let stage = match job.progress.stage() {
            Stage::Compressing => s.stage_compressing,
            Stage::Encrypting => s.stage_encrypting,
            Stage::Decrypting => s.stage_decrypting,
            Stage::Extracting => s.stage_extracting,
            Stage::Idle => "…",
        };
        let i = job
            .index
            .load(Ordering::Relaxed)
            .min(job.names.len().saturating_sub(1));
        let name = job.names.get(i).cloned().unwrap_or_default();
        let fraction = job.progress.fraction();
        let progress = job.progress.clone();
        v_flex()
            .gap(px(10.))
            .child(
                h_flex()
                    .gap(px(12.))
                    .child(one_line(text(13., p.ink).flex_1()).child(format!(
                        "{stage}… {}/{} · {name}",
                        i + 1,
                        job.names.len()
                    )))
                    .when_some(fraction, |el, f| {
                        el.child(
                            text(13., p.ink2)
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("{:.0}%", f * 100.)),
                        )
                    })
                    .child(pill("cancel", s.cancel).on_click(move |_, _, _| {
                        progress.cancelled.store(true, Ordering::Relaxed)
                    })),
            )
            .child(ui::progress_bar(fraction, p))
    }

    fn render_results(&self, p: Pal) -> Div {
        let s = t();
        group(
            self.results
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    row()
                        .child(
                            if r.ok { Glyph::Check } else { Glyph::Alert }
                                .icon()
                                .size(px(20.))
                                .text_color(if r.ok { p.success } else { p.danger }),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    one_line(text(13., p.ink))
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(r.name.clone()),
                                )
                                .child(
                                    one_line(text(12., if r.ok { p.ink2 } else { p.danger }))
                                        .child(r.message.clone()),
                                ),
                        )
                        .when_some(r.output.clone(), |el, out| {
                            el.child(
                                icon_btn(("reveal", i), Glyph::Reveal)
                                    .tip(s.show_in_folder)
                                    .on_click(move |_, _, cx| cx.reveal_path(&out)),
                            )
                        })
                        .into_any_element()
                })
                .collect(),
            p,
        )
    }

    fn render_item_rows(&self, target: Target, p: Pal, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let s = t();
        let format_name = match self.settings.format {
            ArchiveFormat::Zip => "ZIP",
            ArchiveFormat::SevenZ => "7z",
        };
        let busy = self.job.is_some();
        self.items(target)
            .iter()
            .enumerate()
            .map(|(i, path)| {
                let sub = if path.is_dir() && target == Target::Encrypt {
                    s.folder_will_pack.replace("{}", format_name)
                } else {
                    path.parent()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                };
                row()
                    .child(item_glyph(path).icon().size(px(20.)).text_color(p.accent))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(one_line(text(13., p.ink)).child(display_name(path)))
                            .child(one_line(text(12., p.ink3)).child(sub)),
                    )
                    .when(!busy, |el| {
                        el.child(
                            icon_btn(("remove", i), Glyph::Close)
                                .size(px(24.))
                                .tip(s.remove)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let list = this.items_mut(target);
                                    if i < list.len() {
                                        list.remove(i);
                                    }
                                    cx.notify();
                                })),
                        )
                    })
                    .into_any_element()
            })
            .collect()
    }

    fn primary_label(&self, target: Target) -> String {
        let s = t();
        let n = self.items(target).len();
        let verb = match target {
            Target::Encrypt => s.encrypt,
            Target::Decrypt => s.decrypt,
        };
        if n > 1 {
            format!("{verb} · {n}")
        } else {
            verb.to_string()
        }
    }

    // ---------------------------------------------------------------- compact view

    fn render_compact(&self, p: Pal, cx: &mut Context<Self>) -> AnyElement {
        let target = self.target();
        let showing_results =
            self.job.is_none() && self.results_target == target && !self.results.is_empty();
        let body = if self.items(target).is_empty() && self.job.is_none() && !showing_results {
            self.render_empty(p, cx).into_any_element()
        } else {
            self.render_ready(target, showing_results, p, cx)
                .into_any_element()
        };
        div()
            .id("compact")
            .size_full()
            .flex()
            .flex_col()
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.drop_auto(paths.paths().to_vec(), cx)
            }))
            .child(body)
            .into_any_element()
    }

    fn render_empty(&self, p: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        v_flex().flex_1().p(px(20.)).pt(px(4.)).child(
            v_flex()
                .id("drop")
                .flex_1()
                .items_center()
                .justify_center()
                .gap(px(14.))
                .px(px(24.))
                .rounded(px(18.))
                .border_2()
                .border_dashed()
                .border_color(p.hairline)
                .drag_over::<ExternalPaths>(move |style, _, _, _| {
                    style.border_color(p.accent).bg(p.accent_soft)
                })
                .child(
                    // The illustration: a padlock in a soft double halo.
                    div()
                        .size(px(112.))
                        .rounded_full()
                        .bg(p.accent_soft.opacity(0.5))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .size(px(80.))
                                .rounded_full()
                                .bg(p.accent_soft)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(Glyph::Lock.icon().size(px(40.)).text_color(p.accent)),
                        ),
                )
                .child(
                    text(20., p.ink)
                        .pt(px(6.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(s.drop_title),
                )
                .child(
                    text(13., p.ink2)
                        .max_w(px(360.))
                        .text_center()
                        .child(s.drop_sub),
                )
                .child(
                    h_flex()
                        .pt(px(8.))
                        .gap(px(10.))
                        .child(pill("files", s.choose_files).glyph(Glyph::File).on_click(
                            cx.listener(|this, _, window, cx| this.pick_auto(false, window, cx)),
                        ))
                        .child(
                            pill("folder", s.choose_folder)
                                .glyph(Glyph::Folder)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.pick_auto(true, window, cx)
                                })),
                        ),
                ),
        )
    }

    /// The summary card: a stack of tiles, the names and the direction chip.
    fn render_summary_card(&self, target: Target, p: Pal, cx: &mut Context<Self>) -> Div {
        let s = t();
        let items = self.items(target);
        let busy = self.job.is_some();
        let (name, more, sub, glyph) = match items.first() {
            Some(first) => (
                display_name(first),
                (items.len() > 1)
                    .then(|| s.and_more.replace("{n}", &(items.len() - 1).to_string())),
                if items.len() > 1 {
                    items[1..]
                        .iter()
                        .map(|p| display_name(p))
                        .collect::<Vec<_>>()
                        .join(", ")
                } else {
                    first
                        .parent()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                },
                item_glyph(first),
            ),
            // Everything finished: show what came out.
            None => (
                self.results
                    .first()
                    .map(|r| r.name.clone())
                    .unwrap_or_default(),
                (self.results.len() > 1).then(|| {
                    s.and_more
                        .replace("{n}", &(self.results.len() - 1).to_string())
                }),
                String::new(),
                Glyph::Sealed,
            ),
        };
        let stacked = items.len() > 1;
        let tile = |left: f32, top: f32, bg: Hsla| {
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(38.))
                .h(px(44.))
                .rounded(px(8.))
                .bg(bg)
        };
        let (chip_glyph, chip_text) = match target {
            Target::Encrypt => (Glyph::Lock, s.will_encrypt),
            Target::Decrypt => (Glyph::Unlock, s.will_decrypt),
        };
        v_flex()
            .rounded(px(14.))
            .bg(p.group)
            .when(!p.dark, |el| el.border_1().border_color(p.hairline))
            .overflow_hidden()
            .child(
                h_flex()
                    .id("summary")
                    .gap(px(14.))
                    .p(px(14.))
                    .when(!items.is_empty(), |el| {
                        el.cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                            this.show_list = !this.show_list;
                            cx.notify();
                        }))
                    })
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .size(px(52.))
                            .when(stacked, |el| {
                                el.child(tile(13., 0., p.accent.opacity(0.3))).child(tile(
                                    2.,
                                    3.,
                                    p.accent.opacity(0.55),
                                ))
                            })
                            .child(
                                tile(7., 6., p.accent)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(glyph.icon().size(px(22.)).text_color(p.on_accent)),
                            ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                h_flex()
                                    .min_w_0()
                                    .gap(px(6.))
                                    .child(
                                        one_line(text(15., p.ink))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(name),
                                    )
                                    .when_some(more, |el, more| {
                                        el.child(text(15., p.ink2).flex_none().child(more))
                                    }),
                            )
                            .when(!sub.is_empty(), |el| {
                                el.child(one_line(text(12., p.ink2)).child(sub))
                            }),
                    )
                    .when(!items.is_empty() && !busy, |el| {
                        el.child(
                            chip(chip_glyph, chip_text, p)
                                .cursor_pointer()
                                .hover(move |st| st.bg(p.accent_soft.opacity(1.6)))
                                .tooltip(|w, cx| {
                                    gpui_kit::component::tooltip::Tooltip::new(t().switch_mode)
                                        .build(w, cx)
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.switch_target(cx)
                                })),
                        )
                    }),
            )
            .when(self.show_list && !items.is_empty(), |el| {
                el.child(div().h(px(1.)).bg(p.hairline))
                    .children(self.render_item_rows(target, p, cx))
            })
    }

    fn render_ready(
        &self,
        target: Target,
        showing_results: bool,
        p: Pal,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let s = t();
        let content = v_flex()
            .gap(px(18.))
            .child(self.render_summary_card(target, p, cx))
            .map(|el| {
                if let Some(job) = self.job.as_ref() {
                    el.child(self.render_progress(job, p))
                } else if showing_results {
                    el.child(self.render_results(p))
                        .children(self.render_backup_reminder(p, cx))
                } else {
                    el.child(
                        v_flex()
                            .gap(px(14.))
                            .child(self.render_method_tabs(target, p, cx))
                            .child(self.render_key_fields(target, p, cx)),
                    )
                    .child(
                        v_flex()
                            .gap(px(10.))
                            .child(
                                h_flex()
                                    .id("options")
                                    .gap(px(8.))
                                    .h(px(40.))
                                    .px(px(12.))
                                    .rounded(px(10.))
                                    .border_1()
                                    .border_color(p.hairline)
                                    .cursor_pointer()
                                    .hover(move |st| st.bg(p.fill.opacity(0.5)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_options = !this.show_options;
                                        cx.notify();
                                    }))
                                    .child(
                                        Glyph::Disclose
                                            .icon()
                                            .size(px(14.))
                                            .text_color(p.ink2)
                                            .when(self.show_options, |icon| {
                                                icon.rotate(radians(std::f32::consts::FRAC_PI_2))
                                            }),
                                    )
                                    .child(text(13., p.ink).flex_none().child(s.options))
                                    .child(
                                        one_line(text(12., p.ink2).flex_1().text_right())
                                            .child(self.options_summary(target)),
                                    ),
                            )
                            .when(self.show_options, |el| {
                                el.child(self.render_options(target, p, cx))
                            }),
                    )
                }
            });

        let footer = h_flex().gap(px(10.)).map(|el| {
            if self.job.is_some() {
                el
            } else if showing_results {
                el.child(
                    pill("done", s.done)
                        .primary()
                        .large()
                        .grow()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.results.clear();
                            cx.notify();
                        })),
                )
            } else {
                el.child(pill("clear", s.cancel).large().on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.items_mut(target).clear();
                        this.show_list = false;
                        cx.notify();
                    },
                )))
                .child(
                    pill("run", self.primary_label(target))
                        .primary()
                        .large()
                        .grow()
                        .glyph(match target {
                            Target::Encrypt => Glyph::Lock,
                            Target::Decrypt => Glyph::Unlock,
                        })
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.start(target, window, cx)),
                        ),
                )
            }
        });

        v_flex()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("compact-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(content.px(px(24.)).pt(px(6.)).pb(px(16.))),
            )
            .child(footer.px(px(24.)).pt(px(4.)).pb(px(20.)))
    }

    /// Compact view's file picker: routes the picks like a drop.
    fn pick_auto(&mut self, directories: bool, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: !directories,
            directories,
            multiple: true,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                this.update(cx, |this, cx| this.drop_auto(paths, cx)).ok();
            }
        })
        .detach();
    }

    // ---------------------------------------------------------------- full view

    fn render_sidebar(&self, p: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let entries = [
            (Glyph::Lock, s.tab_encrypt, self.enc_items.len()),
            (Glyph::Unlock, s.tab_decrypt, self.dec_items.len()),
            (Glyph::Key, s.tab_keys, 0),
        ];
        v_flex()
            .w(px(200.))
            .flex_none()
            .h_full()
            .px(px(10.))
            .py(px(8.))
            .gap(px(2.))
            .bg(p.sidebar)
            .border_r_1()
            .border_color(p.hairline)
            .children(
                entries
                    .into_iter()
                    .enumerate()
                    .map(|(i, (glyph, label, count))| {
                        let on = self.tab == i;
                        h_flex()
                            .id(("nav", i))
                            .h(px(34.))
                            .px(px(10.))
                            .gap(px(10.))
                            .rounded(px(8.))
                            .cursor_pointer()
                            .map(|el| {
                                if on {
                                    el.bg(p.accent_soft).text_color(p.accent)
                                } else {
                                    el.text_color(p.ink).hover(move |st| st.bg(p.fill))
                                }
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.tab = i;
                                cx.notify();
                            }))
                            .child(glyph.icon().size(px(17.)).text_color(if on {
                                p.accent
                            } else {
                                p.ink2
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(13.))
                                    .font_weight(if on {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .child(label),
                            )
                            .when(count > 0, |el| {
                                el.child(text(12., p.ink3).child(count.to_string()))
                            })
                    }),
            )
            .child(self.render_history(p, cx))
    }

    /// "Recent": the tasks done in this app, newest first. A click shows the result.
    fn render_history(&self, p: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let offset = ::time::UtcOffset::current_local_offset().unwrap_or(::time::UtcOffset::UTC);
        let today = ::time::OffsetDateTime::now_utc().to_offset(offset).date();
        let history = &self.settings.history;
        v_flex()
            .flex_1()
            .min_h_0()
            .mt(px(14.))
            .child(
                h_flex()
                    .h(px(24.))
                    .pl(px(10.))
                    .justify_between()
                    .child(
                        text(11., p.ink3)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(s.recent),
                    )
                    .when(!history.is_empty(), |el| {
                        el.child(
                            icon_btn("clear-history", Glyph::Close)
                                .size(px(22.))
                                .tip(s.clear_history)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.settings.history.clear();
                                    this.settings.save();
                                    cx.notify();
                                })),
                        )
                    }),
            )
            .when(history.is_empty(), |el| {
                el.child(text(12., p.ink3).px(px(10.)).py(px(4.)).child(s.no_history))
            })
            .child(
                v_flex()
                    .id("history")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(history.iter().enumerate().map(|(i, h)| {
                        let when = ::time::OffsetDateTime::from_unix_timestamp(h.at)
                            .map(|t| t.to_offset(offset))
                            .map(|t| {
                                if t.date() == today {
                                    format!("{:02}:{:02}", t.hour(), t.minute())
                                } else {
                                    format!(
                                        "{:02}-{:02} {:02}:{:02}",
                                        t.month() as u8,
                                        t.day(),
                                        t.hour(),
                                        t.minute()
                                    )
                                }
                            })
                            .unwrap_or_default();
                        let (glyph, color) = match (h.ok, h.encrypt) {
                            (false, _) => (Glyph::Alert, p.danger),
                            (true, true) => (Glyph::Lock, p.ink2),
                            (true, false) => (Glyph::Unlock, p.ink2),
                        };
                        let output = h.output.clone().filter(|o| o.exists());
                        h_flex()
                            .id(("hist", i))
                            .flex_none()
                            .gap(px(9.))
                            .px(px(10.))
                            .py(px(5.))
                            .rounded(px(8.))
                            .child(glyph.icon().size(px(14.)).text_color(color))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(one_line(text(12., p.ink)).child(h.name.clone()))
                                    .child(text(11., p.ink3).child(when)),
                            )
                            .when_some(output, |el, out| {
                                el.cursor_pointer()
                                    .hover(move |st| st.bg(p.fill))
                                    .on_click(move |_, _, cx| cx.reveal_path(&out))
                            })
                    })),
            )
    }

    fn render_full(&self, p: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let (title, body, footer) = match self.tab {
            0 | 1 => {
                let target = self.target();
                (
                    if target == Target::Encrypt {
                        s.tab_encrypt
                    } else {
                        s.tab_decrypt
                    },
                    self.render_section(target, p, cx).into_any_element(),
                    Some(self.render_section_footer(target, p, cx)),
                )
            }
            _ => (s.tab_keys, self.render_keys(p, cx).into_any_element(), None),
        };
        h_flex()
            .size_full()
            .child(self.render_sidebar(p, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        div()
                            .id("full-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(
                                v_flex()
                                    .max_w(px(760.))
                                    .px(px(28.))
                                    .pt(px(12.))
                                    .pb(px(24.))
                                    .gap(px(22.))
                                    .child(
                                        text(24., p.ink).font_weight(FontWeight::BOLD).child(title),
                                    )
                                    .child(body),
                            ),
                    )
                    .when_some(footer, |el, footer| el.child(footer)),
            )
    }

    fn render_section(&self, target: Target, p: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let mut rows = self.render_item_rows(target, p, cx);
        rows.push(
            row()
                .gap(px(4.))
                .child(
                    pill(("add-files", target as usize), s.add_files)
                        .plain()
                        .glyph(Glyph::Add)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.pick_items(target, false, window, cx)
                        })),
                )
                .when(target == Target::Encrypt, |el| {
                    el.child(
                        pill("add-folder", s.add_folder)
                            .plain()
                            .glyph(Glyph::Folder)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.pick_items(Target::Encrypt, true, window, cx)
                            })),
                    )
                })
                .into_any_element(),
        );
        let showing_results =
            self.job.is_none() && self.results_target == target && !self.results.is_empty();
        v_flex()
            .gap(px(22.))
            .child(
                v_flex()
                    .id(("drop-list", target as usize))
                    .rounded(px(12.))
                    .drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(p.accent_soft))
                    .on_drop(cx.listener(move |this, paths: &ExternalPaths, _, cx| {
                        this.add_items(target, paths.paths().to_vec());
                        cx.notify();
                    }))
                    .child(section_label(s.items, p))
                    .child(group(rows, p)),
            )
            .child(
                v_flex()
                    .gap(px(14.))
                    .child(self.render_method_tabs(target, p, cx))
                    .child(self.render_key_fields(target, p, cx)),
            )
            .child(
                v_flex()
                    .child(section_label(s.options, p))
                    .child(self.render_options(target, p, cx)),
            )
            .when(showing_results, |el| {
                el.child(
                    v_flex()
                        .child(section_label(s.results, p))
                        .child(self.render_results(p))
                        .children(
                            self.render_backup_reminder(p, cx)
                                .map(|card| card.mt(px(10.))),
                        ),
                )
            })
    }

    fn render_section_footer(&self, target: Target, p: Pal, cx: &mut Context<Self>) -> AnyElement {
        let s = t();
        let bar = h_flex()
            .flex_none()
            .gap(px(10.))
            .px(px(28.))
            .py(px(12.))
            .border_t_1()
            .border_color(p.hairline);
        if let Some(job) = self.job.as_ref() {
            return bar
                .child(self.render_progress(job, p).flex_1())
                .into_any_element();
        }
        let empty = self.items(target).is_empty();
        bar.child(div().flex_1())
            .when(!empty, |el| {
                el.child(
                    pill(("clear", target as usize), s.clear).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.items_mut(target).clear();
                            cx.notify();
                        },
                    )),
                )
            })
            .child(
                pill(("run", target as usize), self.primary_label(target))
                    .primary()
                    .glyph(match target {
                        Target::Encrypt => Glyph::Lock,
                        Target::Decrypt => Glyph::Unlock,
                    })
                    .disabled(empty)
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.start(target, window, cx)),
                    ),
            )
            .into_any_element()
    }

    fn render_keys(&self, p: Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let mono = cx.theme().mono_font_family.clone();

        let mut col = v_flex()
            .gap(px(22.))
            .child(text(13., p.ink2).child(s.keys_intro))
            .child(group(
                vec![
                    row()
                        .justify_between()
                        .child(
                            v_flex()
                                .flex_1()
                                .gap(px(2.))
                                .child(text(13., p.ink).child(s.post_quantum))
                                .child(text(12., p.ink2).child(s.pq_hint)),
                        )
                        .child(
                            Switch::new("pq")
                                .checked(self.settings.post_quantum)
                                .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                    this.settings.post_quantum = *checked;
                                    this.settings.save();
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                ],
                p,
            ));
        if !self.keys.unreadable.is_empty() {
            col = col.child(
                text(12., p.warning).child(
                    s.keys_unreadable
                        .replace("{}", &self.keys.unreadable.len().to_string()),
                ),
            );
        }
        let Some(current) = self.keys.current() else {
            return col.child(
                h_flex().child(
                    pill("generate", s.generate)
                        .primary()
                        .glyph(Glyph::Key)
                        .on_click(cx.listener(|this, _, window, cx| this.generate_key(window, cx))),
                ),
            );
        };

        // ---- the current key
        let info = &current.info;
        let public = info.public.clone();
        let secret = current.secret.expose_secret().to_string();
        let masked = format!("{}{}", &secret[..secret.len().min(20)], "•".repeat(12));
        let mono_text = |size: f32, color: Hsla, s: String| {
            div()
                .font_family(mono.clone())
                .text_size(px(size))
                .text_color(color)
                .child(s)
        };
        let card = v_flex()
            .w_full()
            .gap(px(10.))
            .px(px(14.))
            .py(px(12.))
            .rounded(px(12.))
            .bg(p.group)
            .when(!p.dark, |el| el.border_1().border_color(p.hairline))
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(tag(s.in_use, p.success))
                    .when(!info.backed_up, |el| {
                        el.child(tag(s.not_backed_up, p.warning))
                    })
                    .child(text(12., p.ink2).child(made(info))),
            )
            .child(mono_text(12., p.ink, abbreviate(&public)).line_height(px(18.)))
            .child(
                h_flex()
                    .ml(px(-10.))
                    .gap(px(4.))
                    .child(
                        pill("copy-pub", s.copy)
                            .plain()
                            .glyph(Glyph::Copy)
                            .on_click({
                                let public = public.clone();
                                cx.listener(move |this, _, window, cx| {
                                    this.send_public(&public, PublicAction::Copy, window, cx)
                                })
                            }),
                    )
                    .child(
                        pill("save-pub", s.export_public)
                            .plain()
                            .glyph(Glyph::Export)
                            .on_click({
                                let public = public.clone();
                                cx.listener(move |this, _, window, cx| {
                                    this.send_public(&public, PublicAction::Export, window, cx)
                                })
                            }),
                    )
                    .child(pill("use-pub", s.use_for_encrypt).plain().on_click({
                        let public = public.clone();
                        cx.listener(move |this, _, window, cx| {
                            append_text(&this.enc_recipients, &public, window, cx);
                            this.set_mode(Target::Encrypt, 1);
                            this.tab = 0;
                            cx.notify();
                        })
                    })),
            )
            .child(div().h(px(1.)).bg(p.hairline))
            .child(
                h_flex()
                    .gap(px(4.))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(text(12., p.ink2).child(s.private_key))
                            .child(one_line(mono_text(12., p.ink2, masked))),
                    )
                    .child(
                        pill("copy-sec", s.copy)
                            .plain()
                            .glyph(Glyph::Copy)
                            .on_click({
                                // Copying the private key out counts as backing it up.
                                let (public, secret) = (public.clone(), secret.clone());
                                cx.listener(move |this, _, window, cx| {
                                    this.copy(secret.clone(), window, cx);
                                    this.mark_backed_up(&public);
                                    cx.notify();
                                })
                            }),
                    )
                    .child(pill("use-sec", s.use_for_decrypt).plain().on_click({
                        let secret = secret.clone();
                        cx.listener(move |this, _, window, cx| {
                            this.dec_identity
                                .update(cx, |st, cx| st.set_value(secret.clone(), window, cx));
                            this.set_mode(Target::Decrypt, 1);
                            this.tab = 1;
                            cx.notify();
                        })
                    }))
                    .child({
                        let open = {
                            let public = public.clone();
                            cx.listener(move |this, _, _, cx| {
                                // Warn first: see `render_dialog`.
                                this.dialog = Some(Dialog::Export {
                                    public: public.clone(),
                                    then: None,
                                });
                                cx.notify();
                            })
                        };
                        if info.backed_up {
                            pill("save-sec", s.save_key)
                                .plain()
                                .glyph(Glyph::Export)
                                .on_click(open)
                        } else {
                            pill("save-sec", s.back_up).warning().on_click(open)
                        }
                    }),
            );
        col =
            col.child(
                v_flex()
                    .child(
                        h_flex()
                            .justify_between()
                            .px(px(4.))
                            .pb(px(2.))
                            .child(
                                text(12., p.ink2)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(s.current_key),
                            )
                            .child(
                                pill("new-key", s.new_key)
                                    .plain()
                                    .glyph(Glyph::Add)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.generate_key(window, cx)
                                    })),
                            ),
                    )
                    .child(card),
            );

        // ---- earlier keys
        let recent: Vec<AnyElement> = self
            .keys
            .list
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, k)| {
                let public = k.info.public.clone();
                let status = if k.info.backed_up {
                    s.backed_up
                } else {
                    s.not_backed_up
                };
                row()
                    .child(
                        div()
                            .flex_none()
                            .size(px(30.))
                            .rounded(px(8.))
                            .bg(p.accent_soft)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Glyph::Key.icon().size(px(16.)).text_color(p.accent)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(one_line(mono_text(12., p.ink, short_key(&public))))
                            .child(one_line(
                                text(12., if k.info.backed_up { p.ink2 } else { p.warning })
                                    .child(format!("{} · {status}", made(&k.info))),
                            )),
                    )
                    .child(pill(("use-key", i), s.use_key).plain().on_click({
                        let public = public.clone();
                        cx.listener(move |this, _, _, cx| this.use_key(&public, cx))
                    }))
                    .child(
                        icon_btn(("del-key", i), Glyph::Close)
                            .tip(s.delete_key)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.dialog = Some(Dialog::Delete {
                                    public: public.clone(),
                                });
                                cx.notify();
                            })),
                    )
                    .into_any_element()
            })
            .collect();
        if !recent.is_empty() {
            col = col.child(
                v_flex()
                    .child(section_label(s.recent_keys, p))
                    .child(group(recent, p)),
            );
        }
        col.child(
            v_flex()
                .gap(px(10.))
                .items_start()
                .child(text(12., p.ink2).px(px(4.)).child(s.keys_saved_hint))
                .child(
                    div()
                        .id("del-current")
                        .px(px(10.))
                        .py(px(5.))
                        .rounded_full()
                        .cursor_pointer()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.danger)
                        .hover(move |st| st.bg(p.danger.opacity(0.1)))
                        .child(s.delete_key)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.dialog = Some(Dialog::Delete {
                                public: public.clone(),
                            });
                            cx.notify();
                        })),
                ),
        )
    }

    /// Under the results of an encryption to a key made here whose private key has no
    /// backup: those files are lost with the computer, so say so until it is backed up.
    fn render_backup_reminder(&self, p: Pal, cx: &mut Context<Self>) -> Option<Div> {
        if self.results_target != Target::Encrypt || !self.results.iter().any(|r| r.ok) {
            return None;
        }
        let key = self.keys.not_backed_up(&self.results_keys).next()?;
        let s = t();
        let public = key.info.public.clone();
        Some(
            h_flex()
                .w_full()
                .items_start()
                .gap(px(12.))
                .px(px(14.))
                .py(px(12.))
                .rounded(px(12.))
                .bg(p.warning.opacity(0.12))
                .child(
                    Glyph::Warning
                        .icon()
                        .size(px(20.))
                        .flex_none()
                        .text_color(p.warning),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(4.))
                        .items_start()
                        .child(
                            text(13., p.ink)
                                .font_weight(FontWeight::BOLD)
                                .child(s.backup_title),
                        )
                        .child(
                            text(13., p.ink)
                                .line_height(relative(1.45))
                                .child(s.backup_body.replace("{}", &short_key(&public))),
                        )
                        .child(
                            div().pt(px(6.)).child(
                                pill("backup-now", s.backup_button).warning().on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        this.dialog = Some(Dialog::Export {
                                            public: public.clone(),
                                            then: None,
                                        });
                                        cx.notify();
                                    }),
                                ),
                            ),
                        ),
                ),
        )
    }
}

/// A small coloured label, such as "In use" or "Not backed up".
fn tag(label: &'static str, color: Hsla) -> Div {
    div()
        .flex_none()
        .px(px(8.))
        .py(px(1.))
        .rounded_full()
        .bg(color.opacity(0.14))
        .text_color(color)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
}

/// A key with its middle left out: `age1pq1j7nrfmh…kn3u3l`.
fn short_key(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    if chars.len() <= 21 {
        return key.to_string();
    }
    let head: String = chars[..14].iter().collect();
    let tail: String = chars[chars.len() - 6..].iter().collect();
    format!("{head}…{tail}")
}

/// `Post-quantum key · 09:41`, or the date for a key made on another day.
fn made(info: &KeyInfo) -> String {
    let s = t();
    let kind = if info.post_quantum() {
        s.kind_pq
    } else {
        s.kind_x25519
    };
    let when = parse_utc(&info.created)
        .map(|at| {
            let offset =
                ::time::UtcOffset::current_local_offset().unwrap_or(::time::UtcOffset::UTC);
            let at = at.to_offset(offset);
            let now = ::time::OffsetDateTime::now_utc().to_offset(offset);
            if at.date() == now.date() {
                format!("{:02}:{:02}", at.hour(), at.minute())
            } else {
                format!("{}-{:02}-{:02}", at.year(), at.month() as u8, at.day())
            }
        })
        .unwrap_or_else(|| info.created.chars().take(10).collect());
    format!("{kind} · {when}")
}

/// Reads `2026-12-11T09:41:00Z`, as [`now_utc`] writes it.
fn parse_utc(s: &str) -> Option<::time::OffsetDateTime> {
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<u32>().ok();
    let date = ::time::Date::from_calendar_date(
        n(0..4)? as i32,
        ::time::Month::try_from(n(5..7)? as u8).ok()?,
        n(8..10)? as u8,
    )
    .ok()?;
    let time = ::time::Time::from_hms(n(11..13)? as u8, n(14..16)? as u8, n(17..19)? as u8).ok()?;
    Some(::time::PrimitiveDateTime::new(date, time).assume_utc())
}

impl Render for AgeVault {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = ui::pal(cx);
        let body = if self.settings.advanced {
            self.render_full(p, cx).into_any_element()
        } else {
            self.render_compact(p, cx)
        };
        let dialog = self.render_dialog(p, cx);
        v_flex()
            .relative()
            .size_full()
            .bg(p.ground)
            .text_color(p.ink)
            .child(self.render_title_bar(p, cx))
            .child(div().flex_1().min_h_0().flex().flex_col().child(body))
            .children(dialog)
    }
}

impl AgeVault {
    /// The open dialog: the private-key warning before an export (losing the key, or
    /// letting it leak, is the one mistake encryption cannot undo), "back up first"
    /// before a key without a backup goes out, or confirming a key's deletion.
    fn render_dialog(&self, p: Pal, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = t();
        let dialog = self.dialog.as_ref()?;
        let close = cx.listener(|this, _, _, cx| {
            this.dialog = None;
            cx.notify();
        });
        let (color, title, body, ok, no) = match dialog {
            Dialog::Export { public, then } => {
                let (public, then) = (public.clone(), *then);
                (
                    p.warning,
                    s.warn_title,
                    s.warn_body,
                    pill("dialog-ok", s.warn_ok).primary().on_click(cx.listener(
                        move |this, _, window, cx| {
                            this.dialog = None;
                            this.save_key(&public, then, window, cx);
                            cx.notify();
                        },
                    )),
                    pill("dialog-no", s.cancel).on_click(close),
                )
            }
            Dialog::ShareFirst { public, action } => {
                let action = *action;
                let warned = |this: &mut Self, public: &str| {
                    if let Some(k) = this.keys.get_mut(public) {
                        k.info.share_warned = true;
                    }
                    this.persist_keys();
                };
                (
                    p.warning,
                    s.share_first_title,
                    s.share_first_body,
                    pill("dialog-ok", s.back_up_now).primary().on_click({
                        let public = public.clone();
                        cx.listener(move |this, _, _, cx| {
                            warned(this, &public);
                            this.dialog = Some(Dialog::Export {
                                public: public.clone(),
                                then: Some(action),
                            });
                            cx.notify();
                        })
                    }),
                    pill("dialog-no", s.continue_anyway).on_click({
                        let public = public.clone();
                        cx.listener(move |this, _, window, cx| {
                            warned(this, &public);
                            this.dialog = None;
                            this.do_public(&public, action, window, cx);
                            cx.notify();
                        })
                    }),
                )
            }
            Dialog::Delete { public } => {
                let public = public.clone();
                (
                    p.danger,
                    s.delete_title,
                    s.delete_body,
                    pill("dialog-ok", s.delete).danger().on_click(cx.listener(
                        move |this, _, window, cx| {
                            this.dialog = None;
                            this.delete_key(&public, window, cx);
                        },
                    )),
                    pill("dialog-no", s.cancel).on_click(close),
                )
            }
        };
        let glyph = if matches!(dialog, Dialog::Delete { .. }) {
            Glyph::Close
        } else {
            Glyph::Warning
        };
        Some(
            div()
                .id("dialog")
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                .bg(black().opacity(if p.dark { 0.55 } else { 0.32 }))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    v_flex()
                        .w(px(380.))
                        .items_center()
                        .gap(px(12.))
                        .px(px(24.))
                        .pt(px(26.))
                        .pb(px(20.))
                        .rounded(px(16.))
                        .bg(p.group)
                        .border_1()
                        .border_color(p.hairline)
                        .shadow_lg()
                        .child(
                            div()
                                .size(px(60.))
                                .rounded_full()
                                .bg(color.opacity(0.14))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(glyph.icon().size(px(32.)).text_color(color)),
                        )
                        .child(
                            text(16., p.ink)
                                .mt(px(2.))
                                .font_weight(FontWeight::BOLD)
                                .text_center()
                                .child(title),
                        )
                        .child(
                            text(13., p.ink2)
                                .text_center()
                                .line_height(relative(1.5))
                                .child(body),
                        )
                        .child(
                            v_flex()
                                .w_full()
                                .mt(px(8.))
                                .gap(px(8.))
                                .child(h_flex().w_full().child(ok.large().grow()))
                                .child(h_flex().w_full().child(no.large().grow())),
                        ),
                )
                .into_any_element(),
        )
    }
}
