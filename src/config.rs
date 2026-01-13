use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    NoConfigDir,
    CreateDirFailed(String),
    SerializeFailed(String),
    WriteFailed(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoConfigDir => write!(f, "Could not determine config directory"),
            Self::CreateDirFailed(e) => write!(f, "Failed to create config dir: {}", e),
            Self::SerializeFailed(e) => write!(f, "Failed to serialize: {}", e),
            Self::WriteFailed(e) => write!(f, "Failed to write config: {}", e),
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct Settings {
    pub api_key: String,
}

impl Settings {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
        }
    }

    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("proofer").join("settings.json"))
    }

    pub fn load() -> Self {
        Self::config_path()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|content| serde_json::from_str(&content).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        let path = Self::config_path().ok_or(ConfigError::NoConfigDir)?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| ConfigError::CreateDirFailed(e.to_string()))?;
        }

        let content =
            serde_json::to_string_pretty(self).map_err(|e| ConfigError::SerializeFailed(e.to_string()))?;

        fs::write(&path, content).map_err(|e| ConfigError::WriteFailed(e.to_string()))?;

        Ok(())
    }

    pub fn has_api_key(&self) -> bool {
        !self.api_key.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_has_empty_api_key() {
        let settings = Settings::default();
        assert!(settings.api_key.is_empty());
        assert!(!settings.has_api_key());
    }

    #[test]
    fn new_settings_stores_api_key() {
        let settings = Settings::new("test-key-123");
        assert_eq!(settings.api_key, "test-key-123");
        assert!(settings.has_api_key());
    }

    #[test]
    fn settings_serializes_to_json() {
        let settings = Settings::new("my-api-key");
        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("my-api-key"));
    }

    #[test]
    fn settings_deserializes_from_json() {
        let json = r#"{"api_key": "deserialized-key"}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.api_key, "deserialized-key");
    }

    #[test]
    fn settings_roundtrip() {
        let original = Settings::new("roundtrip-key");
        let json = serde_json::to_string(&original).unwrap();
        let restored: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(original, restored);
    }

    #[test]
    fn config_path_is_under_config_dir() {
        if let Some(path) = Settings::config_path() {
            assert!(path.ends_with("proofer/settings.json"));
        }
    }

    #[test]
    fn config_error_display() {
        assert_eq!(
            ConfigError::NoConfigDir.to_string(),
            "Could not determine config directory"
        );
        assert_eq!(
            ConfigError::CreateDirFailed("permission denied".into()).to_string(),
            "Failed to create config dir: permission denied"
        );
    }
}
