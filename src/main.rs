mod api;
mod app;
mod config;
mod ui;

use iced::window;
use iced::{Size, Theme};

fn main() -> iced::Result {
    iced::application(app::new, app::update, ui::view)
        .title("Proofer")
        .theme(theme)
        .window(window::Settings {
            size: Size::new(450.0, 500.0),
            resizable: true,
            decorations: true,
            ..Default::default()
        })
        .run()
}

fn theme(_state: &app::State) -> Theme {
    Theme::TokyoNight
}
