// Hide the console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod archive;
mod crypto;
mod i18n;
mod jobs;
mod settings;
mod ui;

use gpui_kit::component::TitleBar;
use gpui_kit::*;

fn main() {
    let settings = settings::Settings::load();
    i18n::set_lang(settings.lang.unwrap_or_else(i18n::Lang::system));
    // Files passed on the command line ("Open with", or dropped on the exe) are queued.
    let opened: Vec<std::path::PathBuf> = std::env::args_os()
        .skip(1)
        .map(Into::into)
        .filter(|p: &std::path::PathBuf| p.exists())
        .collect();

    application().with_assets(ui::Assets).run(move |cx| {
        init(cx);
        let dark = settings.dark.unwrap_or_else(|| {
            matches!(
                cx.window_appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            )
        });
        ui::apply_theme(dark, cx);

        // Quit when the main window is closed.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let (w, h) = if settings.advanced {
            app::FULL_SIZE
        } else {
            app::COMPACT_SIZE
        };
        let options = WindowOptions {
            titlebar: Some(TitleBar::title_bar_options()),
            window_bounds: Some(WindowBounds::centered(None, size(px(w), px(h)), cx)),
            window_min_size: Some(size(px(480.), px(520.))),
            app_id: Some("AgeVault".into()),
            ..Default::default()
        };
        open_window(options, cx, move |window, cx| {
            cx.new(|cx| {
                let mut view = app::AgeVault::new(settings, window, cx);
                view.open_paths(opened, cx);
                view
            })
        })
        .detach_and_log_err(cx);
    });
}
