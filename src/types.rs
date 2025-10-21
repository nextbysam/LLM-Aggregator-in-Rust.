use serde::{Deserialize, Serialize};

/// Represents a message in the conversation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl Message {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: content.into(),
        }
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: content.into(),
        }
    }
}

/// Request payload for the Anannas API
#[derive(Debug, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
}

/// Response from the Anannas API
#[derive(Debug, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    pub index: u32,
    pub message: Message,
    pub finish_reason: String,
}

impl ChatResponse {
    /// Extract the content from the first choice
    pub fn content(&self) -> Option<&str> {
        self.choices
            .first()
            .map(|choice| choice.message.content.as_str())
    }
}

/// Available LLM providers and models
#[derive(Debug, Clone)]
pub enum LlmModel {
    OpenAiGpt4,
    OpenAiGpt35Turbo,
    AnthropicClaude3Sonnet,
    Custom(String),
}

impl LlmModel {
    /// Convert to the format expected by Anannas API (provider/model-name)
    pub fn as_str(&self) -> &str {
        match self {
            LlmModel::OpenAiGpt4 => "openai/gpt-4o",
            LlmModel::OpenAiGpt35Turbo => "openai/gpt-3.5-turbo",
            LlmModel::AnthropicClaude3Sonnet => "anthropic/claude-3-sonnet-20240229",
            LlmModel::Custom(s) => s.as_str(),
        }
    }

    /// Parse a string into an LlmModel
    pub fn from_str(s: &str) -> Self {
        match s {
            "openai/gpt-4o" | "gpt-4" | "gpt4" => LlmModel::OpenAiGpt4,
            "openai/gpt-3.5-turbo" | "gpt-3.5" | "gpt35" => LlmModel::OpenAiGpt35Turbo,
            "anthropic/claude-3-sonnet-20240229" | "claude" | "claude-3" => {
                LlmModel::AnthropicClaude3Sonnet
            }
            custom => LlmModel::Custom(custom.to_string()),
        }
    }

    /// Get all available preset models
    pub fn all_presets() -> Vec<LlmModel> {
        vec![
            LlmModel::OpenAiGpt4,
            LlmModel::OpenAiGpt35Turbo,
            LlmModel::AnthropicClaude3Sonnet,
        ]
    }
}

/// Result of comparing multiple model responses
#[derive(Debug)]
pub struct ComparisonResult {
    pub prompt: String,
    pub responses: Vec<ModelResponse>,
}

#[derive(Debug)]
pub struct ModelResponse {
    pub model: LlmModel,
    pub content: String,
    pub duration_ms: u128,
}
