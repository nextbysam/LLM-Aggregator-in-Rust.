use crate::client::LlmClient;
use crate::error::Result;
use crate::types::{ComparisonResult, LlmModel, ModelResponse};
use std::time::Instant;

/// Aggregator for managing multiple LLM interactions
pub struct LlmAggregator {
    client: LlmClient,
}

impl LlmAggregator {
    pub fn new(client: LlmClient) -> Self {
        Self { client }
    }

    /// Switch to a different model and send a message
    pub async fn switch_model(
        &self,
        model: &LlmModel,
        message: impl Into<String>,
    ) -> Result<String> {
        self.client.send_message(model, message).await
    }

    /// Compare responses from multiple models for the same prompt
    pub async fn compare(
        &self,
        models: Vec<LlmModel>,
        prompt: impl Into<String> + Clone,
    ) -> Result<ComparisonResult> {
        let prompt_string = prompt.into();
        let mut responses = Vec::new();

        for model in models {
            let start = Instant::now();

            match self.client.send_message(&model, prompt_string.clone()).await {
                Ok(content) => {
                    let duration = start.elapsed();
                    responses.push(ModelResponse {
                        model: model.clone(),
                        content,
                        duration_ms: duration.as_millis(),
                    });
                }
                Err(e) => {
                    // Still add the error response to show what failed
                    let duration = start.elapsed();
                    responses.push(ModelResponse {
                        model: model.clone(),
                        content: format!("Error: {}", e),
                        duration_ms: duration.as_millis(),
                    });
                }
            }
        }

        Ok(ComparisonResult {
            prompt: prompt_string,
            responses,
        })
    }

    /// Compare models concurrently (faster for multiple models)
    pub async fn compare_concurrent(
        &self,
        models: Vec<LlmModel>,
        prompt: impl Into<String> + Clone,
    ) -> Result<ComparisonResult> {
        let prompt_string = prompt.into();
        let mut response_data = Vec::new();

        // Start timing and make concurrent calls
        let start_times: Vec<_> = models.iter().map(|_| Instant::now()).collect();
        let results = self.client.send_to_multiple(&models, prompt_string.clone()).await;

        // Combine results with timing data
        for (i, (model, result)) in models.iter().zip(results.iter()).enumerate() {
            let duration = start_times[i].elapsed();
            let content = match result {
                Ok(content) => content.clone(),
                Err(e) => format!("Error: {}", e),
            };

            response_data.push(ModelResponse {
                model: model.clone(),
                content,
                duration_ms: duration.as_millis(),
            });
        }

        Ok(ComparisonResult {
            prompt: prompt_string,
            responses: response_data,
        })
    }

    /// Select the best model based on a given strategy
    /// This is where you'll implement model selection logic!
    pub fn select_model(&self, strategy: &ModelSelectionStrategy) -> LlmModel {
        // TODO(human): Implement model selection logic
        // Based on the strategy parameter, return the appropriate model
        //
        // Hint: Use a match statement on the strategy enum
        // Consider what each strategy means:
        // - Fastest: which model typically responds quickest?
        // - MostCapable: which model is most powerful?
        // - Balanced: what's a good middle ground?
        // - CostEffective: which model is cheapest?
        
        let final_model = match strategy {
            ModelSelectionStrategy::Fastest => LlmModel::OpenAiGpt4, 
            ModelSelectionStrategy::MostCapable => LlmModel::OpenAiGpt4,
            ModelSelectionStrategy::Balanced => LlmModel::OpenAiGpt4,
            ModelSelectionStrategy::CostEffective => LlmModel::OpenAiGpt4,
        };

        return final_model;
    }
}


/// Strategies for selecting which model to use
#[derive(Debug, Clone)]
pub enum ModelSelectionStrategy {
    /// Prioritize response speed
    Fastest,
    /// Prioritize model capability/quality
    MostCapable,
    /// Balance between speed and quality
    Balanced,
    /// Minimize API costs
    CostEffective,
}
