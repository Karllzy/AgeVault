//! AgeVault's own look: design tokens, the bundled icon set and a few small
//! controls (pill buttons, segmented controls, grouped lists) drawn to match
//! the design kit, so the app does not look like a generic component demo.

use std::borrow::Cow;
use std::rc::Rc;
use std::sync::{Arc, LazyLock};

use gpui_kit::component::{
    ActiveTheme as _, Icon, Theme, ThemeMode, h_flex, tooltip::Tooltip, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

// ------------------------------------------------------------------ tokens

/// The palette. One accent colour; everything else is graphite and grey.
#[derive(Clone, Copy)]
pub struct Pal {
    pub dark: bool,
    /// Window background.
    pub ground: Hsla,
    /// Grouped-list and card background.
    pub group: Hsla,
    pub sidebar: Hsla,
    pub hairline: Hsla,
    pub ink: Hsla,
    pub ink2: Hsla,
    pub ink3: Hsla,
    pub accent: Hsla,
    pub accent_soft: Hsla,
    pub on_accent: Hsla,
    /// Fill of secondary controls.
    pub fill: Hsla,
    /// The selected segment of a segmented control.
    pub raised: Hsla,
    pub fill_hover: Hsla,
    pub success: Hsla,
    pub danger: Hsla,
    pub warning: Hsla,
}

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

fn hexa(v: u32) -> Hsla {
    rgba(v).into()
}

impl Pal {
    pub fn new(dark: bool) -> Pal {
        if dark {
            Pal {
                dark,
                ground: hex(0x1C1C1E),
                group: hex(0x2C2C2E),
                sidebar: hex(0x232325),
                hairline: hex(0x3A3A3C),
                ink: hex(0xF5F5F7),
                ink2: hex(0xA1A1A6),
                ink3: hex(0x8E8E93),
                accent: hex(0x0A84FF),
                accent_soft: hexa(0x0A84FF2E),
                on_accent: hex(0xFFFFFF),
                fill: hex(0x3A3A3C),
                raised: hex(0x636366),
                fill_hover: hex(0x48484A),
                success: hex(0x30D158),
                danger: hex(0xFF6961),
                warning: hex(0xFF9F0A),
            }
        } else {
            Pal {
                dark,
                ground: hex(0xF5F5F7),
                group: hex(0xFFFFFF),
                sidebar: hex(0xECECEF),
                hairline: hex(0xE5E5EA),
                ink: hex(0x1D1D1F),
                ink2: hex(0x6E6E73),
                ink3: hex(0x86868B),
                accent: hex(0x0071E3),
                accent_soft: hexa(0x0071E31A),
                on_accent: hex(0xFFFFFF),
                fill: hex(0xE8E8ED),
                raised: hex(0xFFFFFF),
                fill_hover: hex(0xDCDCE1),
                success: hex(0x1A7F37),
                danger: hex(0xC4291C),
                warning: hex(0xB25000),
            }
        }
    }
}

pub fn pal(cx: &App) -> Pal {
    Pal::new(cx.theme().mode.is_dark())
}

/// Switches light/dark and repaints the component library in our palette, so
/// inputs, switches and menus match the custom controls.
pub fn apply_theme(dark: bool, cx: &mut App) {
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
    let p = Pal::new(dark);
    Theme::update(cx, |t| {
        t.radius = px(9.);
        t.radius_lg = px(12.);
        t.shadow = false;
        let c = &mut t.colors;
        // Fields sit on white (or raised grey in dark mode), like grouped lists.
        c.background = p.group;
        c.foreground = p.ink;
        c.border = p.hairline;
        c.input = p.hairline;
        c.ring = p.accent;
        c.caret = p.accent;
        c.selection = p.accent_soft;
        c.primary = p.accent;
        c.primary_hover = p.accent.opacity(0.9);
        c.primary_active = p.accent.opacity(0.8);
        c.primary_foreground = p.on_accent;
        c.accent = p.fill;
        c.accent_foreground = p.ink;
        c.muted = p.fill;
        c.muted_foreground = p.ink2;
        c.secondary = p.fill;
        c.secondary_hover = p.fill_hover;
        c.secondary_foreground = p.ink;
        c.switch = p.fill_hover;
        c.switch_thumb = hex(0xFFFFFF);
        c.popover = p.group;
        c.popover_foreground = p.ink;
        c.list_hover = p.fill;
        c.list_active = p.accent_soft;
        c.list_active_border = p.accent_soft;
        c.title_bar = p.ground;
        c.title_bar_border = p.ground;
        c.success = p.success;
        c.danger = p.danger;
        c.warning = p.warning;
        c.progress_bar = p.accent;
        c.window_border = p.hairline;
    });
}

// ------------------------------------------------------------------ icons

macro_rules! glyph_table {
    ($($g:ident => $file:literal),* $(,)?) => {
        /// The bundled icon set: 24-unit grid, 1.7 stroke, round caps.
        #[derive(Clone, Copy, PartialEq, Eq)]
        pub enum Glyph {
            $($g),*
        }

        impl Glyph {
            fn file(self) -> &'static str {
                match self { $(Glyph::$g => $file),* }
            }
        }
        fn glyph_bytes(path: &str) -> Option<&'static [u8]> {
            match path {
                $(concat!("av/", $file, ".svg") => Some(include_bytes!(concat!("../assets/icons/", $file, ".svg")).as_slice()),)*
                _ => None,
            }
        }
    };
}

glyph_table! {
    Lock => "lock", Unlock => "unlock", Key => "key", Sealed => "sealed",
    Folder => "folder", FolderLock => "folder-lock", File => "file", FileAge => "file-age",
    Archive => "archive", Reveal => "reveal", Copy => "copy", Language => "language",
    Dark => "dark", Light => "light", Add => "add", Disclose => "disclose", Close => "close",
    Check => "check", Alert => "alert", Sidebar => "sidebar", Compact => "compact",
    OpenFolder => "open-folder", Password => "password", People => "people",
    Export => "export", Warning => "warning",
}

impl Glyph {
    pub fn icon(self) -> Icon {
        Icon::empty().path(format!("av/{}.svg", self.file()))
    }
}

impl From<Glyph> for Icon {
    fn from(g: Glyph) -> Icon {
        g.icon()
    }
}

/// Serves our icons under `av/` and everything else from gpui-kit.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        match glyph_bytes(path) {
            Some(bytes) => Ok(Some(Cow::Borrowed(bytes))),
            None => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        gpui_kit::assets::Assets.list(path)
    }
}

static APP_ICON: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../assets/app-icon.svg").to_vec(),
    ))
});

pub fn app_icon(size: Pixels) -> impl IntoElement {
    img(APP_ICON.clone()).size(size).flex_none()
}

// ------------------------------------------------------------------ controls

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    /// Text only, in the accent colour.
    Plain,
}

/// A capsule button.
#[derive(IntoElement)]
pub struct Pill {
    id: ElementId,
    label: SharedString,
    glyph: Option<Glyph>,
    kind: Kind,
    large: bool,
    grow: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

pub fn pill(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Pill {
    Pill {
        id: id.into(),
        label: label.into(),
        glyph: None,
        kind: Kind::Secondary,
        large: false,
        grow: false,
        disabled: false,
        on_click: None,
    }
}

impl Pill {
    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }
    pub fn plain(mut self) -> Self {
        self.kind = Kind::Plain;
        self
    }
    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }
    pub fn glyph(mut self, g: Glyph) -> Self {
        self.glyph = Some(g);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Pill {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = pal(cx);
        let (bg, hover, fg) = match self.kind {
            Kind::Primary => (p.accent, p.accent.opacity(0.88), p.on_accent),
            Kind::Secondary => (p.fill, p.fill_hover, p.ink),
            Kind::Plain => (p.ground.opacity(0.), p.accent_soft, p.accent),
        };
        let height = if self.large { px(40.) } else { px(30.) };
        h_flex()
            .id(self.id)
            .flex_none()
            .when(self.grow, |el| el.flex_1())
            .h(height)
            .px(if self.kind == Kind::Plain {
                px(10.)
            } else if self.large {
                px(20.)
            } else {
                px(14.)
            })
            .gap(px(7.))
            .justify_center()
            .rounded_full()
            .bg(bg)
            .text_color(fg)
            .text_size(if self.large { px(14.) } else { px(13.) })
            .font_weight(if self.kind == Kind::Primary {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .whitespace_nowrap()
            .when_some(self.glyph, |el, g| {
                el.child(g.icon().size(if self.large { px(16.) } else { px(14.) }))
            })
            .child(self.label)
            .map(|el| {
                if self.disabled {
                    el.opacity(0.4)
                } else {
                    el.cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .active(|s| s.opacity(0.85))
                        .when_some(self.on_click, |el, f| {
                            el.on_click(move |e, w, cx| {
                                cx.stop_propagation();
                                f(e, w, cx)
                            })
                        })
                }
            })
    }
}

/// A round, borderless icon button.
#[derive(IntoElement)]
pub struct IconBtn {
    id: ElementId,
    glyph: Glyph,
    tip: Option<SharedString>,
    size: Pixels,
    on_click: Option<ClickHandler>,
}

pub fn icon_btn(id: impl Into<ElementId>, glyph: Glyph) -> IconBtn {
    IconBtn {
        id: id.into(),
        glyph,
        tip: None,
        size: px(28.),
        on_click: None,
    }
}

impl IconBtn {
    pub fn tip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tip = Some(tip.into());
        self
    }
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for IconBtn {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = pal(cx);
        h_flex()
            .id(self.id)
            .flex_none()
            .size(self.size)
            .justify_center()
            .rounded_full()
            .text_color(p.ink2)
            .cursor_pointer()
            .hover(move |s| s.bg(p.fill).text_color(p.ink))
            .active(move |s| s.bg(p.fill_hover))
            .child(self.glyph.icon().size(self.size * 0.57))
            .when_some(self.tip, |el, tip| {
                el.tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
            })
            .when_some(self.on_click, |el, f| {
                el.on_click(move |e, w, cx| {
                    cx.stop_propagation();
                    f(e, w, cx)
                })
            })
    }
}

/// A segmented control: a grey track with the selected segment raised.
#[derive(IntoElement)]
pub struct Segmented {
    id: ElementId,
    labels: Vec<SharedString>,
    selected: usize,
    on_select: Option<SelectHandler>,
}

pub fn segmented(
    id: impl Into<ElementId>,
    labels: impl IntoIterator<Item = impl Into<SharedString>>,
    selected: usize,
) -> Segmented {
    Segmented {
        id: id.into(),
        labels: labels.into_iter().map(Into::into).collect(),
        selected,
        on_select: None,
    }
}

impl Segmented {
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Segmented {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = pal(cx);
        h_flex()
            .id(self.id.clone())
            .flex_none()
            .h(px(28.))
            .p(px(2.))
            .gap(px(2.))
            .rounded(px(8.))
            .bg(p.fill)
            .children(self.labels.into_iter().enumerate().map(|(i, label)| {
                let on = i == self.selected;
                let f = self.on_select.clone();
                h_flex()
                    .id(i)
                    .h_full()
                    .px(px(12.))
                    .justify_center()
                    .rounded(px(6.))
                    .text_size(px(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .map(|el| {
                        if on {
                            el.bg(p.raised).text_color(p.ink).shadow_xs()
                        } else {
                            el.text_color(p.ink2)
                                .cursor_pointer()
                                .hover(move |s| s.text_color(p.ink))
                        }
                    })
                    .when_some(f.filter(|_| !on), |el, f| {
                        el.on_click(move |_, w, cx| f(i, w, cx))
                    })
                    .child(label)
            }))
    }
}

/// A small capsule label, e.g. "Will encrypt".
pub fn chip(glyph: Glyph, text: impl Into<SharedString>, p: Pal) -> Stateful<Div> {
    h_flex()
        .id("chip")
        .flex_none()
        .gap(px(5.))
        .h(px(24.))
        .px(px(10.))
        .rounded_full()
        .bg(p.accent_soft)
        .text_color(p.accent)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .child(glyph.icon().size(px(12.)))
        .child(text.into())
}

/// An inset grouped list: rows on a rounded card, divided by hairlines.
pub fn group(rows: Vec<AnyElement>, p: Pal) -> Div {
    let n = rows.len();
    v_flex()
        .w_full()
        .rounded(px(12.))
        .bg(p.group)
        .when(!p.dark, |el| el.border_1().border_color(p.hairline))
        .overflow_hidden()
        .children(rows.into_iter().enumerate().flat_map(move |(i, row)| {
            let divider = (i + 1 < n).then(|| {
                div()
                    .h(px(1.))
                    .ml(px(14.))
                    .bg(p.hairline)
                    .into_any_element()
            });
            std::iter::once(row).chain(divider)
        }))
}

/// One row of a grouped list.
pub fn row() -> Div {
    h_flex()
        .w_full()
        .min_h(px(44.))
        .px(px(14.))
        .py(px(6.))
        .gap(px(10.))
}

/// A row with a label on the left and a control on the right.
pub fn labeled_row(label: impl Into<SharedString>, control: impl IntoElement, p: Pal) -> Div {
    row()
        .justify_between()
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.ink)
                .child(label.into()),
        )
        .child(control)
}

/// The small heading above a group.
pub fn section_label(text: impl Into<SharedString>, p: Pal) -> Div {
    div()
        .px(px(4.))
        .pb(px(6.))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.ink2)
        .child(text.into())
}

/// A thin progress bar. `None` draws an empty track.
pub fn progress_bar(fraction: Option<f32>, p: Pal) -> Div {
    div()
        .w_full()
        .h(px(6.))
        .rounded_full()
        .bg(p.fill)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .rounded_full()
                .bg(p.accent)
                .w(relative(fraction.unwrap_or(0.).clamp(0., 1.))),
        )
}

// ------------------------------------------------------------------ passphrases

/// Rough strength from 0 (weak) to 3 (strong), based on length and the
/// character classes used. Good enough to nudge, not a security audit.
pub fn strength(pass: &str) -> Option<usize> {
    if pass.is_empty() {
        return None;
    }
    let mut pool = 0u32;
    if pass.chars().any(|c| c.is_ascii_lowercase()) {
        pool += 26;
    }
    if pass.chars().any(|c| c.is_ascii_uppercase()) {
        pool += 26;
    }
    if pass.chars().any(|c| c.is_ascii_digit()) {
        pool += 10;
    }
    if pass.chars().any(|c| c.is_ascii_punctuation() || c == ' ') {
        pool += 33;
    }
    if !pass.is_ascii() {
        pool += 100;
    }
    let bits = pass.chars().count() as f64 * f64::from(pool.max(1)).log2();
    Some(match bits {
        b if b < 40. => 0,
        b if b < 60. => 1,
        b if b < 80. => 2,
        _ => 3,
    })
}

/// A random passphrase in the style `kq7mz-r4tpw-8hbnx-v2cfa` (about 99 bits).
pub fn suggest_passphrase() -> String {
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut out = String::with_capacity(23);
    let mut buf = [0u8; 64];
    let mut i = buf.len();
    let mut n = 0;
    while n < 20 {
        if i == buf.len() {
            getrandom::fill(&mut buf).expect("system random number generator");
            i = 0;
        }
        let b = buf[i];
        i += 1;
        // Reject the top of the byte range so every character is equally likely.
        if usize::from(b) >= 256 - 256 % ALPHABET.len() {
            continue;
        }
        if n > 0 && n % 5 == 0 {
            out.push('-');
        }
        out.push(ALPHABET[usize::from(b) % ALPHABET.len()] as char);
        n += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    // Not `super::*`: gpui exports its own `test` attribute.
    use super::{Glyph, glyph_bytes, strength, suggest_passphrase};

    #[test]
    fn suggested_passphrases_are_strong_and_distinct() {
        let a = suggest_passphrase();
        let b = suggest_passphrase();
        assert_eq!(a.len(), 23);
        assert_ne!(a, b);
        assert_eq!(strength(&a), Some(3));
        assert_eq!(strength("abc"), Some(0));
        assert_eq!(strength(""), None);
    }

    #[test]
    fn every_glyph_is_bundled() {
        for g in [
            Glyph::Lock,
            Glyph::OpenFolder,
            Glyph::FolderLock,
            Glyph::Compact,
        ] {
            assert!(glyph_bytes(&format!("av/{}.svg", g.file())).is_some());
        }
    }
}
