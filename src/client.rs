use crate::error::{LlmError, Result};
use crate::types::{ChatRequest, ChatResponse, LlmModel, Message};
use reqwest::Client;
use std::time::Duration;

const API_BASE_URL: &str = "https://api.anannas.ai/v1";
const TIMEOUT_SECONDS: u64 = 30;

/// Client for interacting with the Anannas API
#[derive(Clone)]
pub struct LlmClient {
    client: Client,
    api_key: String,
}

impl LlmClient {
    /// Create a new LlmClient with the provided API key
    pub fn new(api_key: String) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(TIMEOUT_SECONDS))
            .build()
            .map_err(|e| LlmError::ApiError(format!("Failed to build HTTP client: {}", e)))?;

        Ok(Self { client, api_key })
    }

    /// Create a client from the ANANNAS_API_KEY environment variable
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("ANANNAS_API_KEY")
            .map_err(|_| LlmError::EnvVarError("ANANNAS_API_KEY".to_string()))?;

        Self::new(api_key)
    }

    /// Send a single message to a specific model
    pub async fn send_message(
        &self,
        model: &LlmModel,
        message: impl Into<String>,
    ) -> Result<String> {
        let messages = vec![Message::user(message)];
        self.chat(model, messages).await
    }

    /// Send a conversation (multiple messages) to a specific model
    pub async fn chat(&self, model: &LlmModel, messages: Vec<Message>) -> Result<String> {
        let request = ChatRequest {
            model: model.as_str().to_string(),
            messages,
        };

        let response = self
            .client
            .post(format!("{}/chat/completions", API_BASE_URL))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        // Check if the request was successful
        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(LlmError::ApiError(format!(
                "API returned status {}: {}",
                status, error_text
            )));
        }

        let chat_response: ChatResponse = response.json().await?;

        chat_response
            .content()
            .map(|s| s.to_string())
            .ok_or_else(|| LlmError::ApiError("No content in response".to_string()))
    }

    /// Send the same message to multiple models and return all responses
    pub async fn send_to_multiple(
        &self,
        models: &[LlmModel],
        message: impl Into<String> + Clone,
    ) -> Vec<Result<String>> {
        let mut handles = Vec::new();

        // Clone the message for each model
        for model in models {
            let client = self.clone();
            let model = model.clone();
            let msg = message.clone().into();

            // Spawn concurrent requests
            let handle = tokio::spawn(async move { client.send_message(&model, msg).await });

            handles.push(handle);
        }

        // Wait for all requests to complete
        let mut results = Vec::new();
        for handle in handles {
            match handle.await {
                Ok(result) => results.push(result),
                Err(e) => results.push(Err(LlmError::ApiError(format!("Task failed: {}", e)))),
            }
        }

        results
    }
}
