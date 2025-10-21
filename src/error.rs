use thiserror::Error;

/// Custom error types for the LLM aggregator
/// Using thiserror for automatic Display and Error trait implementations
#[derive(Error, Debug)]
pub enum LlmError {
    #[error("API request failed: {0}")]
    ApiError(String),

    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("JSON parsing error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Environment variable not found: {0}")]
    EnvVarError(String),

    #[error("Invalid model format: {0}")]
    InvalidModel(String),
}

pub type Result<T> = std::result::Result<T, LlmError>;
