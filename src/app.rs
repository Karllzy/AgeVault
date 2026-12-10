//! The main window.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use age::secrecy::{ExposeSecret, SecretString};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, IconName, IndexPath, Sizable as _, StyledExt as _,
    Theme, ThemeMode, TitleBar, WindowExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputState, Textarea, TextareaState},
    notification::Notification,
    progress::Progress as ProgressBar,
    select::{Select, SelectEvent, SelectState},
    switch::Switch,
    tab::{Tab, TabBar},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::archive::ArchiveFormat;
use crate::crypto::{self, DecryptKey, EncryptKey, KeyPair};
use crate::i18n::{self, Lang, t};
use crate::jobs::{self, DecryptHint, DecryptOptions, EncryptOptions, Outcome, Stage};
use crate::settings::Settings;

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
}

struct ResultLine {
    ok: bool,
    name: String,
    message: String,
    output: Option<PathBuf>,
}

type LangSelect = SelectState<Vec<&'static str>>;

pub struct AgeVault {
    settings: Settings,
    tab: usize,
    lang_select: Entity<LangSelect>,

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

    keypair: Option<KeyPair>,

    job: Option<RunningJob>,
    results: Vec<ResultLine>,
    results_target: Target,
    _subscriptions: Vec<Subscription>,
}

impl AgeVault {
    pub fn new(settings: Settings, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let s = t();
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

        Self {
            settings,
            tab: 0,
            lang_select,
            enc_items: Vec::new(),
            enc_mode: 0,
            enc_pass,
            enc_pass2,
            enc_recipients,
            enc_output: None,
            dec_items: Vec::new(),
            dec_mode: 0,
            dec_pass,
            dec_identity,
            dec_output: None,
            keypair: None,
            job: None,
            results: Vec::new(),
            results_target: Target::Encrypt,
            _subscriptions: vec![sub],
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

    fn toggle_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = !cx.theme().mode.is_dark();
        Theme::change(
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            Some(window),
            cx,
        );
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
                Ok(r) => EncryptKey::Recipients(r),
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
                            outcome.output.display(),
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

        let summary = t()
            .summary
            .replace("{ok}", &ok.to_string())
            .replace("{fail}", &fail.to_string());
        let note = if fail == 0 {
            Notification::success(summary)
        } else {
            Notification::warning(summary)
        };
        window.push_notification(note, cx);
        cx.notify();
    }

    // ---------------------------------------------------------------- keys

    fn generate_key(&mut self, cx: &mut Context<Self>) {
        self.keypair = Some(KeyPair::generate(self.settings.post_quantum));
        cx.notify();
    }

    fn save_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(kp) = &self.keypair else { return };
        let contents = kp.identity_file_contents(&now_utc());
        let dir = dirs::document_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_default();
        let rx = cx.prompt_for_new_path(&dir, Some("age-key.txt"));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else { return };
            let result = std::fs::write(&path, contents);
            this.update_in(cx, |_, window, cx| {
                let note = match result {
                    Ok(()) => Notification::success(
                        t().saved_to.replace("{}", &path.display().to_string()),
                    ),
                    Err(e) => Notification::error(e.to_string()),
                };
                window.push_notification(note, cx);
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

// -------------------------------------------------------------------- rendering

fn card(cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .gap_3()
        .p_4()
        .rounded(theme.radius_lg)
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
}

fn field_label(text: &'static str) -> Div {
    div().text_sm().font_medium().child(text)
}

impl AgeVault {
    fn render_title_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = cx.theme().mode.is_dark();
        TitleBar::new().child(
            h_flex()
                .w_full()
                .pr_2()
                .justify_between()
                .child(
                    h_flex()
                        .gap_2()
                        .child(Icon::new(IconName::Asterisk).text_color(cx.theme().primary))
                        .child(div().text_sm().font_semibold().child("AgeVault")),
                )
                .child(
                    // `occlude` keeps these controls clickable: without it Windows treats
                    // the whole title bar as a window-drag area.
                    h_flex()
                        .occlude()
                        .gap_1()
                        .child(
                            Icon::new(IconName::Globe)
                                .small()
                                .text_color(cx.theme().muted_foreground),
                        )
                        .child(
                            div()
                                .w(px(124.))
                                .child(Select::new(&self.lang_select).small()),
                        )
                        .child(
                            Button::new("theme")
                                .ghost()
                                .small()
                                .icon(if dark { IconName::Sun } else { IconName::Moon })
                                .tooltip(t().toggle_theme)
                                .on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.toggle_theme(window, cx)
                                    }),
                                ),
                        ),
                ),
        )
    }

    fn render_drop_zone(&self, target: Target, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let theme = cx.theme();
        let (hint, id) = match target {
            Target::Encrypt => (s.drop_hint, "drop-enc"),
            Target::Decrypt => (s.drop_hint_decrypt, "drop-dec"),
        };
        v_flex()
            .id(id)
            .items_center()
            .justify_center()
            .gap_2()
            .py_6()
            .px_4()
            .rounded(theme.radius_lg)
            .border_2()
            .border_dashed()
            .border_color(theme.border)
            .bg(theme.secondary)
            .drag_over::<ExternalPaths>(|style, _, _, cx| {
                style.border_color(cx.theme().primary).bg(cx.theme().accent)
            })
            .on_drop(cx.listener(move |this, paths: &ExternalPaths, _, cx| {
                this.add_items(target, paths.paths().to_vec());
                cx.notify();
            }))
            .child(
                Icon::new(IconName::Inbox)
                    .large()
                    .text_color(theme.muted_foreground),
            )
            .child(div().text_base().font_medium().child(hint))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(s.drop_sub),
            )
            .child(
                h_flex()
                    .gap_2()
                    .pt_1()
                    .child(
                        Button::new(("add-files", target as usize))
                            .outline()
                            .small()
                            .icon(IconName::File)
                            .label(s.add_files)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.pick_items(target, false, window, cx)
                            })),
                    )
                    .when(target == Target::Encrypt, |el| {
                        el.child(
                            Button::new("add-folder")
                                .outline()
                                .small()
                                .icon(IconName::Folder)
                                .label(s.add_folder)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.pick_items(Target::Encrypt, true, window, cx)
                                })),
                        )
                    }),
            )
    }

    fn render_items(&self, target: Target, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let theme = cx.theme();
        let items = match target {
            Target::Encrypt => &self.enc_items,
            Target::Decrypt => &self.dec_items,
        };
        let format_name = match self.settings.format {
            ArchiveFormat::Zip => "ZIP",
            ArchiveFormat::SevenZ => "7z",
        };
        v_flex()
            .gap_1()
            .children(items.iter().enumerate().map(|(i, path)| {
                let is_dir = path.is_dir();
                let sub = if is_dir && target == Target::Encrypt {
                    s.folder_will_pack.replace("{}", format_name)
                } else {
                    path.parent()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                };
                h_flex()
                    .gap_3()
                    .px_3()
                    .py_2()
                    .rounded(theme.radius)
                    .bg(theme.secondary)
                    .child(
                        Icon::new(if is_dir {
                            IconName::Folder
                        } else {
                            IconName::File
                        })
                        .text_color(theme.muted_foreground),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .child(
                                div()
                                    .text_sm()
                                    .font_medium()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(display_name(path)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(sub),
                            ),
                    )
                    .child(
                        Button::new(("remove", i))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Close)
                            .tooltip(s.remove)
                            .disabled(self.job.is_some())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let list = this.items_mut(target);
                                if i < list.len() {
                                    list.remove(i);
                                }
                                cx.notify();
                            })),
                    )
            }))
            .when(items.len() > 1, |el| {
                el.child(
                    h_flex().justify_end().child(
                        Button::new(("clear", target as usize))
                            .ghost()
                            .xsmall()
                            .label(s.clear)
                            .disabled(self.job.is_some())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.items_mut(target).clear();
                                cx.notify();
                            })),
                    ),
                )
            })
    }

    fn render_output_row(&self, target: Target, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let theme = cx.theme();
        let current = match target {
            Target::Encrypt => self.enc_output.clone(),
            Target::Decrypt => self.dec_output.clone(),
        };
        v_flex().gap_2().child(field_label(s.output_folder)).child(
            h_flex()
                .gap_2()
                .child(Icon::new(IconName::FolderOpen).text_color(theme.muted_foreground))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_sm()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .when(current.is_none(), |el| {
                            el.text_color(theme.muted_foreground)
                        })
                        .child(match &current {
                            Some(p) => p.display().to_string(),
                            None => s.same_as_source.to_string(),
                        }),
                )
                .child(
                    Button::new(("choose-out", target as usize))
                        .outline()
                        .small()
                        .label(s.choose)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.pick_output(target, window, cx)
                        })),
                )
                .when(current.is_some(), |el| {
                    el.child(
                        Button::new(("reset-out", target as usize))
                            .ghost()
                            .small()
                            .label(s.reset)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                match target {
                                    Target::Encrypt => this.enc_output = None,
                                    Target::Decrypt => this.dec_output = None,
                                }
                                cx.notify();
                            })),
                    )
                }),
        )
    }

    fn render_action(&self, target: Target, cx: &mut Context<Self>) -> AnyElement {
        let s = t();
        if let Some(job) = self.job.as_ref().filter(|j| j.target == target) {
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
            return v_flex()
                .gap_2()
                .child(
                    h_flex()
                        .gap_2()
                        .justify_between()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_sm()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(format!("{stage}… {}/{} · {name}", i + 1, job.names.len())),
                        )
                        .when_some(fraction, |el, f| {
                            el.child(
                                div()
                                    .text_sm()
                                    .font_medium()
                                    .child(format!("{:.0}%", f * 100.)),
                            )
                        })
                        .child(
                            Button::new("cancel")
                                .ghost()
                                .small()
                                .label(s.cancel)
                                .on_click(move |_, _, _| {
                                    progress.cancelled.store(true, Ordering::Relaxed)
                                }),
                        ),
                )
                .child(ProgressBar::new("progress").value(fraction.unwrap_or(0.) * 100.))
                .into_any_element();
        }

        let (label, empty) = match target {
            Target::Encrypt => (s.encrypt, self.enc_items.is_empty()),
            Target::Decrypt => (s.decrypt, self.dec_items.is_empty()),
        };
        Button::new(("run", target as usize))
            .primary()
            .large()
            .w_full()
            .label(label)
            .disabled(empty || self.job.is_some())
            .on_click(cx.listener(move |this, _, window, cx| match target {
                Target::Encrypt => this.start_encrypt(window, cx),
                Target::Decrypt => this.start_decrypt(window, cx),
            }))
            .into_any_element()
    }

    fn render_results(&self, target: Target, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let theme = cx.theme();
        let visible = self.results_target == target && !self.results.is_empty();
        v_flex().when(visible, |el| {
            el.gap_2()
                .child(field_label(s.results))
                .children(self.results.iter().enumerate().map(|(i, r)| {
                    h_flex()
                        .gap_3()
                        .px_3()
                        .py_2()
                        .rounded(theme.radius)
                        .border_1()
                        .border_color(theme.border)
                        .child(
                            Icon::new(if r.ok {
                                IconName::CircleCheck
                            } else {
                                IconName::CircleX
                            })
                            .text_color(if r.ok {
                                theme.success
                            } else {
                                theme.danger
                            }),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .child(div().text_sm().font_medium().child(r.name.clone()))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(if r.ok {
                                            theme.muted_foreground
                                        } else {
                                            theme.danger
                                        })
                                        .child(r.message.clone()),
                                ),
                        )
                        .when_some(r.output.clone(), |el, out| {
                            el.child(
                                Button::new(("reveal", i))
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::ExternalLink)
                                    .tooltip(s.show_in_folder)
                                    .on_click(move |_, _, cx| cx.reveal_path(&out)),
                            )
                        })
                }))
        })
    }

    fn mode_tabs(
        &self,
        id: &'static str,
        selected: usize,
        labels: [&'static str; 2],
        on_select: impl Fn(&mut Self, usize) + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        TabBar::new(id)
            .segmented()
            .selected_index(selected)
            .on_click(cx.listener(move |this, ix: &usize, _, cx| {
                on_select(this, *ix);
                cx.notify();
            }))
            .child(Tab::new().label(labels[0]))
            .child(Tab::new().label(labels[1]))
    }

    fn render_encrypt(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let format_ix = match self.settings.format {
            ArchiveFormat::Zip => 0,
            ArchiveFormat::SevenZ => 1,
        };
        v_flex()
            .gap_4()
            .child(self.render_drop_zone(Target::Encrypt, cx))
            .child(self.render_items(Target::Encrypt, cx))
            .child(
                card(cx)
                    .child(
                        h_flex()
                            .justify_between()
                            .child(field_label(s.method))
                            .child(self.mode_tabs(
                                "enc-mode",
                                self.enc_mode,
                                [s.passphrase, s.public_keys],
                                |this, ix| this.enc_mode = ix,
                                cx,
                            )),
                    )
                    .map(|el| {
                        if self.enc_mode == 0 {
                            el.child(Input::new(&self.enc_pass).mask_toggle())
                                .child(Input::new(&self.enc_pass2).mask_toggle())
                        } else {
                            let area = self.enc_recipients.clone();
                            el.child(Textarea::new(&self.enc_recipients)).child(
                                h_flex().justify_end().child(
                                    Button::new("load-recipients")
                                        .ghost()
                                        .small()
                                        .icon(IconName::FileText)
                                        .label(s.load_from_file)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.load_text_into(area.clone(), window, cx)
                                        })),
                                ),
                            )
                        }
                    }),
            )
            .child(
                card(cx)
                    .child(
                        h_flex()
                            .justify_between()
                            .child(field_label(s.folder_format))
                            .child(self.mode_tabs(
                                "format",
                                format_ix,
                                ["ZIP", "7z"],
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
                    )
                    .child(
                        Switch::new("armor")
                            .checked(self.settings.armor)
                            .label(s.armor)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.settings.armor = *checked;
                                this.settings.save();
                                cx.notify();
                            })),
                    )
                    .child(self.render_output_row(Target::Encrypt, cx)),
            )
            .child(self.render_action(Target::Encrypt, cx))
            .child(self.render_results(Target::Encrypt, cx))
    }

    fn render_decrypt(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        v_flex()
            .gap_4()
            .child(self.render_drop_zone(Target::Decrypt, cx))
            .child(self.render_items(Target::Decrypt, cx))
            .child(
                card(cx)
                    .child(
                        h_flex()
                            .justify_between()
                            .child(field_label(s.method))
                            .child(self.mode_tabs(
                                "dec-mode",
                                self.dec_mode,
                                [s.passphrase, s.private_key],
                                |this, ix| this.dec_mode = ix,
                                cx,
                            )),
                    )
                    .map(|el| {
                        if self.dec_mode == 0 {
                            el.child(Input::new(&self.dec_pass).mask_toggle())
                        } else {
                            let area = self.dec_identity.clone();
                            el.child(Textarea::new(&self.dec_identity)).child(
                                h_flex().justify_end().child(
                                    Button::new("load-identity")
                                        .ghost()
                                        .small()
                                        .icon(IconName::FileText)
                                        .label(s.load_from_file)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.load_text_into(area.clone(), window, cx)
                                        })),
                                ),
                            )
                        }
                    }),
            )
            .child(
                card(cx)
                    .child(
                        Switch::new("auto-extract")
                            .checked(self.settings.auto_extract)
                            .label(s.auto_extract)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.settings.auto_extract = *checked;
                                this.settings.save();
                                cx.notify();
                            })),
                    )
                    .child(self.render_output_row(Target::Decrypt, cx)),
            )
            .child(self.render_action(Target::Decrypt, cx))
            .child(self.render_results(Target::Decrypt, cx))
    }

    fn render_keys(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let theme = cx.theme();
        let mono = theme.mono_font_family.clone();
        let key_box = |text: String| {
            div()
                .p_3()
                .rounded(theme.radius)
                .bg(theme.secondary)
                .font_family(mono.clone())
                .text_xs()
                .child(text)
        };

        v_flex()
            .gap_4()
            .child(
                card(cx)
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.muted_foreground)
                            .child(s.keys_intro),
                    )
                    .child(
                        Switch::new("pq")
                            .checked(self.settings.post_quantum)
                            .label(s.post_quantum)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.settings.post_quantum = *checked;
                                this.settings.save();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(s.pq_hint),
                    )
                    .child(
                        Button::new("generate")
                            .primary()
                            .label(s.generate)
                            .on_click(cx.listener(|this, _, _, cx| this.generate_key(cx))),
                    ),
            )
            .when_some(self.keypair.as_ref(), |el, kp| {
                let public = kp.public.clone();
                let secret = kp.secret.expose_secret().to_string();
                let masked = format!("{}{}", &secret[..secret.len().min(20)], "•".repeat(24));
                el.child(
                    card(cx)
                        .child(field_label(s.public_key))
                        .child(key_box(public.clone()))
                        .child(
                            h_flex()
                                .gap_2()
                                .justify_end()
                                .child(
                                    Button::new("copy-pub")
                                        .ghost()
                                        .small()
                                        .icon(IconName::Copy)
                                        .label(s.copy)
                                        .on_click({
                                            let public = public.clone();
                                            cx.listener(move |this, _, window, cx| {
                                                this.copy(public.clone(), window, cx)
                                            })
                                        }),
                                )
                                .child(
                                    Button::new("use-pub")
                                        .outline()
                                        .small()
                                        .label(s.use_for_encrypt)
                                        .on_click({
                                            let public = public.clone();
                                            cx.listener(move |this, _, window, cx| {
                                                append_text(
                                                    &this.enc_recipients,
                                                    &public,
                                                    window,
                                                    cx,
                                                );
                                                this.enc_mode = 1;
                                                this.tab = 0;
                                                cx.notify();
                                            })
                                        }),
                                ),
                        ),
                )
                .child(
                    card(cx)
                        .child(field_label(s.secret_key))
                        .child(key_box(masked))
                        .child(
                            h_flex()
                                .gap_2()
                                .justify_end()
                                .child(
                                    Button::new("copy-sec")
                                        .ghost()
                                        .small()
                                        .icon(IconName::Copy)
                                        .label(s.copy)
                                        .on_click({
                                            let secret = secret.clone();
                                            cx.listener(move |this, _, window, cx| {
                                                this.copy(secret.clone(), window, cx)
                                            })
                                        }),
                                )
                                .child(
                                    Button::new("save-sec")
                                        .outline()
                                        .small()
                                        .label(s.save_key)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.save_key(window, cx)
                                        })),
                                )
                                .child(
                                    Button::new("use-sec")
                                        .outline()
                                        .small()
                                        .label(s.use_for_decrypt)
                                        .on_click({
                                            cx.listener(move |this, _, window, cx| {
                                                this.dec_identity.update(cx, |st, cx| {
                                                    st.set_value(secret.clone(), window, cx)
                                                });
                                                this.dec_mode = 1;
                                                this.tab = 1;
                                                cx.notify();
                                            })
                                        }),
                                ),
                        ),
                )
            })
    }
}

impl Render for AgeVault {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = t();
        let body = match self.tab {
            0 => self.render_encrypt(cx).into_any_element(),
            1 => self.render_decrypt(cx).into_any_element(),
            _ => self.render_keys(cx).into_any_element(),
        };
        let theme = cx.theme();
        v_flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(self.render_title_bar(cx))
            .child(
                div()
                    .id("scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(
                        h_flex().w_full().justify_center().child(
                            v_flex()
                                .w_full()
                                .max_w(px(760.))
                                .px_6()
                                .py_5()
                                .gap_5()
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .gap_4()
                                        .child(
                                            div()
                                                .text_sm()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(s.tagline),
                                        )
                                        .child(
                                            TabBar::new("main-tabs")
                                                .segmented()
                                                .selected_index(self.tab)
                                                .on_click(cx.listener(|this, ix: &usize, _, cx| {
                                                    this.tab = *ix;
                                                    cx.notify();
                                                }))
                                                .child(Tab::new().label(s.tab_encrypt))
                                                .child(Tab::new().label(s.tab_decrypt))
                                                .child(Tab::new().label(s.tab_keys)),
                                        ),
                                )
                                .child(body),
                        ),
                    ),
            )
    }
}
