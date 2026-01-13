use iced::widget::{button, column, container, row, scrollable, text, text_editor, text_input, Space};
use iced::{Element, Fill};

use crate::app::{Message, State};

const INPUT_HEIGHT: f32 = 150.0;
const RESULT_HEIGHT: f32 = 150.0;
const SPACING: f32 = 15.0;
const PADDING: f32 = 20.0;
const TEXT_SIZE: f32 = 14.0;
const TITLE_SIZE: f32 = 20.0;

const ERROR_COLOR: [f32; 3] = [0.9, 0.3, 0.3];
const SUCCESS_COLOR: [f32; 3] = [0.3, 0.8, 0.3];

pub fn view(state: &State) -> Element<'_, Message> {
    if state.show_settings {
        return view_settings(state);
    }
    view_main(state)
}

fn view_main(state: &State) -> Element<'_, Message> {
    let header = row![
        Space::new().width(Fill),
        button(text("Settings")).on_press(Message::ToggleSettings),
    ];

    let input_editor = text_editor(&state.input)
        .placeholder("Enter text to make more professional...")
        .on_action(Message::InputChanged)
        .height(INPUT_HEIGHT);

    let submit_button = submit_button(state.loading);

    let mut content = column![header, input_editor, submit_button].spacing(SPACING);

    if let Some(ref error) = state.error {
        content = content.push(error_text(error));
    }

    if let Some(ref result) = state.result {
        content = content.push(result_section(result));
    }

    wrap_content(content)
}

fn view_settings(state: &State) -> Element<'_, Message> {
    let api_key_input = text_input("Enter your OpenAI API key...", &state.api_key_input)
        .on_input(Message::ApiKeyChanged)
        .padding(10)
        .secure(true);

    let buttons = row![
        button(text("Save")).on_press(Message::SaveSettings),
        button(text("Back")).on_press(Message::ToggleSettings),
    ]
    .spacing(10);

    let mut content = column![
        text("Settings").size(TITLE_SIZE),
        text("OpenAI API Key:").size(TEXT_SIZE),
        api_key_input,
        buttons,
    ]
    .spacing(SPACING);

    if state.settings_saved {
        content = content.push(text("Settings saved!").color(SUCCESS_COLOR));
    }

    if let Some(ref error) = state.error {
        content = content.push(error_text(error));
    }

    wrap_content(content)
}

fn submit_button(loading: bool) -> iced::widget::Button<'static, Message> {
    if loading {
        button(text("Rewriting...")).width(Fill)
    } else {
        button(text("Rewrite")).on_press(Message::Submit).width(Fill)
    }
}

fn error_text(error: &str) -> Element<'_, Message> {
    container(text(error).color(ERROR_COLOR))
        .padding(10)
        .into()
}

fn result_section(result: &str) -> Element<'_, Message> {
    column![
        text("Rewritten:").size(TEXT_SIZE),
        scrollable(
            container(text(result).size(TEXT_SIZE))
                .padding(10)
                .width(Fill)
        )
        .height(RESULT_HEIGHT),
        row![
            Space::new().width(Fill),
            button(text("Copy")).on_press(Message::CopyResult),
        ]
    ]
    .spacing(8)
    .into()
}

fn wrap_content<'a>(content: iced::widget::Column<'a, Message>) -> Element<'a, Message> {
    container(content)
        .padding(PADDING)
        .center_x(Fill)
        .width(Fill)
        .height(Fill)
        .into()
}
