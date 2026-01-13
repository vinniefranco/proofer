use iced::widget::text_editor;
use iced::Task;

use crate::api;
use crate::config::Settings;

#[derive(Debug, Clone)]
pub enum Message {
    InputChanged(text_editor::Action),
    Submit,
    ApiResponse(Result<String, String>),
    CopyResult,
    ApiKeyChanged(String),
    SaveSettings,
    ToggleSettings,
}

pub struct State {
    pub input: text_editor::Content,
    pub result: Option<String>,
    pub loading: bool,
    pub error: Option<String>,
    pub settings: Settings,
    pub api_key_input: String,
    pub show_settings: bool,
    pub settings_saved: bool,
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

impl State {
    pub fn input_text(&self) -> String {
        self.input.text()
    }

    pub fn clear_error(&mut self) {
        self.error = None;
    }

    pub fn set_error(&mut self, error: impl Into<String>) {
        self.error = Some(error.into());
    }

    pub fn start_loading(&mut self) {
        self.loading = true;
        self.error = None;
        self.result = None;
    }

    pub fn finish_loading(&mut self, result: Result<String, String>) {
        self.loading = false;
        match result {
            Ok(text) => {
                self.result = Some(text);
                self.error = None;
            }
            Err(e) => {
                self.error = Some(e);
            }
        }
    }
}

pub fn new() -> (State, Task<Message>) {
    (State::default(), Task::none())
}

pub fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::InputChanged(action) => {
            state.input.perform(action);
            Task::none()
        }
        Message::Submit => handle_submit(state),
        Message::ApiResponse(result) => {
            state.finish_loading(result);
            Task::none()
        }
        Message::CopyResult => handle_copy(state),
        Message::ApiKeyChanged(key) => {
            state.api_key_input = key;
            state.settings_saved = false;
            Task::none()
        }
        Message::SaveSettings => handle_save_settings(state),
        Message::ToggleSettings => {
            state.show_settings = !state.show_settings;
            state.settings_saved = false;
            Task::none()
        }
    }
}

fn handle_submit(state: &mut State) -> Task<Message> {
    let input_text = state.input_text();

    if input_text.trim().is_empty() {
        state.set_error("Please enter some text");
        return Task::none();
    }

    state.start_loading();
    let api_key = state.settings.api_key.clone();

    Task::perform(
        async move {
            api::proofread(input_text, api_key)
                .await
                .map_err(|e| e.to_string())
        },
        Message::ApiResponse,
    )
}

fn handle_copy(state: &State) -> Task<Message> {
    if let Some(ref result) = state.result {
        iced::clipboard::write(result.clone())
    } else {
        Task::none()
    }
}

fn handle_save_settings(state: &mut State) -> Task<Message> {
    state.settings.api_key = state.api_key_input.clone();
    match state.settings.save() {
        Ok(()) => {
            state.settings_saved = true;
            state.clear_error();
        }
        Err(e) => {
            state.set_error(e.to_string());
        }
    }
    Task::none()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_state() -> State {
        State {
            input: text_editor::Content::new(),
            result: None,
            loading: false,
            error: None,
            settings: Settings::default(),
            api_key_input: String::new(),
            show_settings: false,
            settings_saved: false,
        }
    }

    #[test]
    fn default_state_is_not_loading() {
        let state = create_test_state();
        assert!(!state.loading);
        assert!(state.result.is_none());
        assert!(state.error.is_none());
    }

    #[test]
    fn start_loading_clears_result_and_error() {
        let mut state = create_test_state();
        state.result = Some("old result".to_string());
        state.error = Some("old error".to_string());

        state.start_loading();

        assert!(state.loading);
        assert!(state.result.is_none());
        assert!(state.error.is_none());
    }

    #[test]
    fn finish_loading_with_ok_sets_result() {
        let mut state = create_test_state();
        state.loading = true;

        state.finish_loading(Ok("new result".to_string()));

        assert!(!state.loading);
        assert_eq!(state.result, Some("new result".to_string()));
        assert!(state.error.is_none());
    }

    #[test]
    fn finish_loading_with_err_sets_error() {
        let mut state = create_test_state();
        state.loading = true;

        state.finish_loading(Err("api error".to_string()));

        assert!(!state.loading);
        assert!(state.result.is_none());
        assert_eq!(state.error, Some("api error".to_string()));
    }

    #[test]
    fn set_error_stores_message() {
        let mut state = create_test_state();
        state.set_error("test error");
        assert_eq!(state.error, Some("test error".to_string()));
    }

    #[test]
    fn clear_error_removes_error() {
        let mut state = create_test_state();
        state.error = Some("error".to_string());
        state.clear_error();
        assert!(state.error.is_none());
    }

    #[test]
    fn toggle_settings_flips_show_settings() {
        let mut state = create_test_state();
        assert!(!state.show_settings);

        let _ = update(&mut state, Message::ToggleSettings);
        assert!(state.show_settings);

        let _ = update(&mut state, Message::ToggleSettings);
        assert!(!state.show_settings);
    }

    #[test]
    fn toggle_settings_clears_saved_flag() {
        let mut state = create_test_state();
        state.settings_saved = true;

        let _ = update(&mut state, Message::ToggleSettings);

        assert!(!state.settings_saved);
    }

    #[test]
    fn api_key_changed_updates_input() {
        let mut state = create_test_state();

        let _ = update(&mut state, Message::ApiKeyChanged("new-key".to_string()));

        assert_eq!(state.api_key_input, "new-key");
    }

    #[test]
    fn api_key_changed_clears_saved_flag() {
        let mut state = create_test_state();
        state.settings_saved = true;

        let _ = update(&mut state, Message::ApiKeyChanged("key".to_string()));

        assert!(!state.settings_saved);
    }

    #[test]
    fn api_response_ok_updates_state() {
        let mut state = create_test_state();
        state.loading = true;

        let _ = update(&mut state, Message::ApiResponse(Ok("polished".to_string())));

        assert!(!state.loading);
        assert_eq!(state.result, Some("polished".to_string()));
    }

    #[test]
    fn api_response_err_sets_error() {
        let mut state = create_test_state();
        state.loading = true;

        let _ = update(&mut state, Message::ApiResponse(Err("failed".to_string())));

        assert!(!state.loading);
        assert_eq!(state.error, Some("failed".to_string()));
    }

    #[test]
    fn new_returns_default_state() {
        let (state, _task) = new();
        assert!(!state.loading);
        assert!(!state.show_settings);
    }
}
