use colored::*;
use llm_aggregator::{
    aggregator::{LlmAggregator, ModelSelectionStrategy},
    client::LlmClient,
    types::LlmModel,
};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "llm-aggregator")]
#[command(about = "A Rust-based LLM aggregator using Anannas API", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Send a message to a specific model
    Send {
        /// The model to use (gpt-4, gpt-3.5, claude, or custom like "openai/gpt-4o")
        #[arg(short, long)]
        model: String,

        /// The message to send
        message: String,
    },

    /// Compare responses from multiple models
    Compare {
        /// Models to compare (comma-separated, e.g., "gpt-4,claude,gpt-3.5")
        #[arg(short, long, value_delimiter = ',')]
        models: Vec<String>,

        /// The message to send to all models
        message: String,

        /// Use concurrent requests (faster)
        #[arg(short, long, default_value = "true")]
        concurrent: bool,
    },

    /// List all available preset models
    List,

    /// Select a model based on a strategy
    Select {
        /// Strategy to use (fastest, capable, balanced, cost-effective)
        strategy: String,

        /// The message to send to the selected model
        message: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file
    dotenv::dotenv().ok();

    let cli = Cli::parse();

    // Create the LLM client
    let client = LlmClient::from_env()?;
    let aggregator = LlmAggregator::new(client);

    match cli.command {
        Commands::Send { model, message } => {
            let model = LlmModel::from_str(&model);
            println!("{}", format!("📤 Sending to {}...", model.as_str()).cyan());

            match aggregator.switch_model(&model, message).await {
                Ok(response) => {
                    println!("\n{}", "Response:".green().bold());
                    println!("{}\n", response);
                }
                Err(e) => {
                    eprintln!("{}", format!("❌ Error: {}", e).red());
                    std::process::exit(1);
                }
            }
        }

        Commands::Compare {
            models,
            message,
            concurrent,
        } => {
            let models: Vec<LlmModel> = models.iter().map(|m| LlmModel::from_str(m)).collect();

            println!(
                "{}",
                format!("🔄 Comparing {} models...", models.len()).cyan()
            );

            let result = if concurrent {
                aggregator.compare_concurrent(models, message).await?
            } else {
                aggregator.compare(models, message).await?
            };

            println!("\n{}", "Comparison Results:".green().bold());
            println!("{}", "=".repeat(80).green());

            for response in result.responses {
                println!("\n{}", format!("Model: {}", response.model.as_str()).yellow().bold());
                println!("{}", format!("Time: {}ms", response.duration_ms).cyan());
                println!("{}", "-".repeat(80).dimmed());
                println!("{}", response.content);
                println!("{}", "=".repeat(80).green());
            }
        }

        Commands::List => {
            println!("\n{}", "Available Preset Models:".green().bold());
            println!("{}", "=".repeat(80).green());

            for model in LlmModel::all_presets() {
                println!("  • {}", model.as_str().cyan());
            }

            println!("\n{}", "You can also use custom models in the format:".yellow());
            println!("  {}", "provider/model-name".cyan());
            println!();
        }

        Commands::Select { strategy, message } => {
            let strategy = match strategy.to_lowercase().as_str() {
                "fastest" | "fast" => ModelSelectionStrategy::Fastest,
                "capable" | "best" | "mostcapable" => ModelSelectionStrategy::MostCapable,
                "balanced" | "balance" => ModelSelectionStrategy::Balanced,
                "cost" | "cheap" | "costeffective" => ModelSelectionStrategy::CostEffective,
                _ => {
                    eprintln!("{}", "❌ Invalid strategy. Use: fastest, capable, balanced, or cost-effective".red());
                    std::process::exit(1);
                }
            };

            let model = aggregator.select_model(&strategy);

            println!(
                "{}",
                format!("🎯 Selected model: {} ({:?})", model.as_str(), strategy).cyan()
            );

            match aggregator.switch_model(&model, message).await {
                Ok(response) => {
                    println!("\n{}", "Response:".green().bold());
                    println!("{}\n", response);
                }
                Err(e) => {
                    eprintln!("{}", format!("❌ Error: {}", e).red());
                    std::process::exit(1);
                }
            }
        }
    }

    Ok(())
}
