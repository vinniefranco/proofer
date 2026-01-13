use iced::widget::{button, column, container, row, scrollable, text, text_editor, text_input, Space};
use iced::window;
use iced::{Element, Fill, Size, Task, Theme};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
enum Message {
    InputChanged(text_editor::Action),
    Submit,
    ApiResponse(Result<String, String>),
    CopyResult,
    ApiKeyChanged(String),
    SaveSettings,
    ToggleSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Settings {
    api_key: String,
}

impl Settings {
    fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("proofer").join("settings.json"))
    }

    fn load() -> Self {
        Self::config_path()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|content| serde_json::from_str(&content).ok())
            .unwrap_or_default()
    }

    fn save(&self) -> Result<(), String> {
        let path = Self::config_path().ok_or("Could not determine config directory")?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {}", e))?;
        }

        let content =
            serde_json::to_string_pretty(self).map_err(|e| format!("Failed to serialize: {}", e))?;

        fs::write(&path, content).map_err(|e| format!("Failed to write config: {}", e))?;

        Ok(())
    }
}

struct State {
    input: text_editor::Content,
    result: Option<String>,
    loading: bool,
    error: Option<String>,
    settings: Settings,
    api_key_input: String,
    show_settings: bool,
    settings_saved: bool,
}

impl Default for State {
    fn default() -> Self {
        let settings = Settings::load();
        let api_key_input = settings.api_key.clone();
        Self {
            input: text_editor::Content::new(),
            result: None,
            loading: false,
            error: None,
            settings,
            api_key_input,
            show_settings: false,
            settings_saved: false,
        }
    }
}

#[derive(Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f32,
}

#[derive(Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct OpenAIResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: String,
}

async fn call_openai(text: String, api_key: String) -> Result<String, String> {
    if api_key.is_empty() {
        return Err("API key not configured. Click Settings to add your OpenAI API key.".to_string());
    }

    let client = reqwest::Client::new();

    let request = OpenAIRequest {
        model: "gpt-4o-mini".to_string(),
        messages: vec![
            ChatMessage {
                role: "system".to_string(),
                content: "You are a professional editor. Rewrite the following text to be more cohesive, professional, and polished. Maintain the original meaning and tone but improve clarity and flow. Only return the rewritten text, no explanations.".to_string(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: text,
            },
        ],
        temperature: 0.7,
    };

    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("API error {}: {}", status, body));
    }

    let openai_response: OpenAIResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    openai_response
        .choices
        .first()
        .map(|c| c.message.content.clone())
        .ok_or_else(|| "No response from API".to_string())
}

fn new() -> (State, Task<Message>) {
    (State::default(), Task::none())
}

fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::InputChanged(action) => {
            state.input.perform(action);
            Task::none()
        }
        Message::Submit => {
            let input_text = state.input.text();
            if input_text.trim().is_empty() {
                state.error = Some("Please enter some text".to_string());
                return Task::none();
            }

            state.loading = true;
            state.error = None;
            state.result = None;

            let api_key = state.settings.api_key.clone();
            Task::perform(call_openai(input_text, api_key), Message::ApiResponse)
        }
        Message::ApiResponse(result) => {
            state.loading = false;
            match result {
                Ok(text) => {
                    state.result = Some(text);
                    state.error = None;
                }
                Err(e) => {
                    state.error = Some(e);
                }
            }
            Task::none()
        }
        Message::CopyResult => {
            if let Some(ref result) = state.result {
                return iced::clipboard::write(result.clone());
            }
            Task::none()
        }
        Message::ApiKeyChanged(key) => {
            state.api_key_input = key;
            state.settings_saved = false;
            Task::none()
        }
        Message::SaveSettings => {
            state.settings.api_key = state.api_key_input.clone();
            match state.settings.save() {
                Ok(()) => {
                    state.settings_saved = true;
                    state.error = None;
                }
                Err(e) => {
                    state.error = Some(e);
                }
            }
            Task::none()
        }
        Message::ToggleSettings => {
            state.show_settings = !state.show_settings;
            state.settings_saved = false;
            Task::none()
        }
    }
}

fn view(state: &State) -> Element<'_, Message> {
    if state.show_settings {
        return view_settings(state);
    }

    let input_editor = text_editor(&state.input)
        .placeholder("Enter text to make more professional...")
        .on_action(Message::InputChanged)
        .height(150);

    let submit_button = if state.loading {
        button(text("Rewriting...")).width(Fill)
    } else {
        button(text("Rewrite")).on_press(Message::Submit).width(Fill)
    };

    let header = row![
        Space::new().width(Fill),
        button(text("Settings")).on_press(Message::ToggleSettings),
    ];

    let mut content = column![header, input_editor, submit_button].spacing(15);

    if let Some(ref error) = state.error {
        content = content.push(container(text(error).color([0.9, 0.3, 0.3])).padding(10));
    }

    if let Some(ref result) = state.result {
        let result_section = column![
            text("Rewritten:").size(14),
            scrollable(
                container(text(result).size(14))
                    .padding(10)
                    .width(Fill)
            )
            .height(150),
            row![
                Space::new().width(Fill),
                button(text("Copy")).on_press(Message::CopyResult),
            ]
        ]
        .spacing(8);

        content = content.push(result_section);
    }

    container(content)
        .padding(20)
        .center_x(Fill)
        .width(Fill)
        .height(Fill)
        .into()
}

fn view_settings(state: &State) -> Element<'_, Message> {
    let api_key_input = text_input("Enter your OpenAI API key...", &state.api_key_input)
        .on_input(Message::ApiKeyChanged)
        .padding(10)
        .secure(true);

    let save_button = button(text("Save")).on_press(Message::SaveSettings);
    let back_button = button(text("Back")).on_press(Message::ToggleSettings);

    let mut content = column![
        text("Settings").size(20),
        text("OpenAI API Key:").size(14),
        api_key_input,
        row![save_button, back_button].spacing(10),
    ]
    .spacing(15);

    if state.settings_saved {
        content = content.push(text("Settings saved!").color([0.3, 0.8, 0.3]));
    }

    if let Some(ref error) = state.error {
        content = content.push(text(error).color([0.9, 0.3, 0.3]));
    }

    container(content)
        .padding(20)
        .center_x(Fill)
        .width(Fill)
        .height(Fill)
        .into()
}

fn theme(_state: &State) -> Theme {
    Theme::TokyoNight
}

pub fn main() -> iced::Result {
    iced::application(new, update, view)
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
