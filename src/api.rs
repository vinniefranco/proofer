use serde::{Deserialize, Serialize};

const OPENAI_API_URL: &str = "https://api.openai.com/v1/chat/completions";
const DEFAULT_MODEL: &str = "gpt-4o-mini";
const DEFAULT_TEMPERATURE: f32 = 0.7;

const SYSTEM_PROMPT: &str = "You are a professional editor. Rewrite the following text to be more cohesive, professional, and polished. Maintain the original meaning and tone but improve clarity and flow. Only return the rewritten text, no explanations.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    NoApiKey,
    RequestFailed(String),
    ApiError { status: u16, body: String },
    ParseFailed(String),
    EmptyResponse,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoApiKey => write!(
                f,
                "API key not configured. Click Settings to add your OpenAI API key."
            ),
            Self::RequestFailed(e) => write!(f, "Request failed: {}", e),
            Self::ApiError { status, body } => write!(f, "API error {}: {}", status, body),
            Self::ParseFailed(e) => write!(f, "Failed to parse response: {}", e),
            Self::EmptyResponse => write!(f, "No response from API"),
        }
    }
}

impl std::error::Error for ApiError {}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: content.into(),
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct OpenAiRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: f32,
}

impl OpenAiRequest {
    pub fn new(messages: Vec<ChatMessage>) -> Self {
        Self {
            model: DEFAULT_MODEL.to_string(),
            messages,
            temperature: DEFAULT_TEMPERATURE,
        }
    }

    pub fn for_proofreading(text: impl Into<String>) -> Self {
        Self::new(vec![
            ChatMessage::system(SYSTEM_PROMPT),
            ChatMessage::user(text),
        ])
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct OpenAiResponse {
    pub choices: Vec<Choice>,
}

impl OpenAiResponse {
    pub fn first_content(&self) -> Option<&str> {
        self.choices.first().map(|c| c.message.content.as_str())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub message: ResponseMessage,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResponseMessage {
    pub content: String,
}

pub async fn proofread(text: String, api_key: String) -> Result<String, ApiError> {
    if api_key.is_empty() {
        return Err(ApiError::NoApiKey);
    }

    let request = OpenAiRequest::for_proofreading(text);
    send_request(&request, &api_key).await
}

async fn send_request(request: &OpenAiRequest, api_key: &str) -> Result<String, ApiError> {
    let client = reqwest::Client::new();

    let response = client
        .post(OPENAI_API_URL)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(request)
        .send()
        .await
        .map_err(|e| ApiError::RequestFailed(e.to_string()))?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let body = response.text().await.unwrap_or_default();
        return Err(ApiError::ApiError { status, body });
    }

    let openai_response: OpenAiResponse = response
        .json()
        .await
        .map_err(|e| ApiError::ParseFailed(e.to_string()))?;

    openai_response
        .first_content()
        .map(|s| s.to_string())
        .ok_or(ApiError::EmptyResponse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_message_system_creates_correct_role() {
        let msg = ChatMessage::system("test content");
        assert_eq!(msg.role, "system");
        assert_eq!(msg.content, "test content");
    }

    #[test]
    fn chat_message_user_creates_correct_role() {
        let msg = ChatMessage::user("user input");
        assert_eq!(msg.role, "user");
        assert_eq!(msg.content, "user input");
    }

    #[test]
    fn openai_request_has_default_model_and_temperature() {
        let request = OpenAiRequest::new(vec![]);
        assert_eq!(request.model, "gpt-4o-mini");
        assert!((request.temperature - 0.7).abs() < f32::EPSILON);
    }

    #[test]
    fn openai_request_for_proofreading_creates_two_messages() {
        let request = OpenAiRequest::for_proofreading("My text");
        assert_eq!(request.messages.len(), 2);
        assert_eq!(request.messages[0].role, "system");
        assert_eq!(request.messages[1].role, "user");
        assert_eq!(request.messages[1].content, "My text");
    }

    #[test]
    fn openai_request_serializes_correctly() {
        let request = OpenAiRequest::for_proofreading("Test");
        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("gpt-4o-mini"));
        assert!(json.contains("Test"));
        assert!(json.contains("system"));
        assert!(json.contains("user"));
    }

    #[test]
    fn openai_response_extracts_first_content() {
        let response = OpenAiResponse {
            choices: vec![Choice {
                message: ResponseMessage {
                    content: "Rewritten text".to_string(),
                },
            }],
        };
        assert_eq!(response.first_content(), Some("Rewritten text"));
    }

    #[test]
    fn openai_response_returns_none_for_empty_choices() {
        let response = OpenAiResponse { choices: vec![] };
        assert_eq!(response.first_content(), None);
    }

    #[test]
    fn openai_response_deserializes_from_json() {
        let json = r#"{
            "choices": [{
                "message": {
                    "content": "Polished text here"
                }
            }]
        }"#;
        let response: OpenAiResponse = serde_json::from_str(json).unwrap();
        assert_eq!(response.first_content(), Some("Polished text here"));
    }

    #[test]
    fn api_error_display_messages() {
        assert!(ApiError::NoApiKey.to_string().contains("API key not configured"));
        assert!(ApiError::RequestFailed("timeout".into())
            .to_string()
            .contains("timeout"));
        assert!(ApiError::ApiError {
            status: 401,
            body: "unauthorized".into()
        }
        .to_string()
        .contains("401"));
        assert!(ApiError::EmptyResponse
            .to_string()
            .contains("No response"));
    }

    #[tokio::test]
    async fn proofread_returns_error_for_empty_api_key() {
        let result = proofread("test".to_string(), "".to_string()).await;
        assert!(matches!(result, Err(ApiError::NoApiKey)));
    }
}
