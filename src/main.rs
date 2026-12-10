// Hide the console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod archive;
mod crypto;
mod i18n;
mod jobs;
mod settings;

use gpui_kit::component::{Theme, ThemeMode, TitleBar};
use gpui_kit::*;

fn main() {
    let settings = settings::Settings::load();
    i18n::set_lang(settings.lang.unwrap_or_else(i18n::Lang::system));

    application().with_assets(assets::Assets).run(move |cx| {
        init(cx);
        match settings.dark {
            Some(dark) => Theme::change(
                if dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                None,
                cx,
            ),
            None => Theme::sync_system_appearance(None, cx),
        }

        // Quit when the main window is closed.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let options = WindowOptions {
            titlebar: Some(TitleBar::title_bar_options()),
            window_bounds: Some(WindowBounds::centered(None, size(px(860.), px(760.)), cx)),
            window_min_size: Some(size(px(600.), px(520.))),
            app_id: Some("AgeVault".into()),
            ..Default::default()
        };
        open_window(options, cx, move |window, cx| {
            cx.new(|cx| app::AgeVault::new(settings, window, cx))
        })
        .detach_and_log_err(cx);
    });
}
