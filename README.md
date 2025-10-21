# LLM Aggregator in Rust

A Rust-based CLI tool for interacting with multiple Large Language Models through the [Anannas API](https://docs.anannas.ai/). This project demonstrates key Rust concepts including async programming, error handling, API integration, and CLI development.

## Features

- 🔄 **Switch** between different LLM providers (OpenAI, Anthropic, etc.)
- 📊 **Compare** responses from multiple models side-by-side
- ⚡ **Concurrent requests** for faster comparisons
- 🎯 **Model selection strategies** (fastest, most capable, balanced, cost-effective)
- 🎨 **Colorful CLI** output for better readability

## Prerequisites

- Rust 1.70+ (install from [rustup.rs](https://rustup.rs/))
- An Anannas API key from [docs.anannas.ai](https://docs.anannas.ai/)

## Setup

1. Clone this repository
2. Copy `.env.example` to `.env`:
   ```bash
   cp .env.example .env
   ```
3. Add your Anannas API key to `.env`:
   ```
   ANANNAS_API_KEY=your_actual_api_key_here
   ```

## Usage

### List available models
```bash
cargo run -- list
```

### Send a message to a specific model
```bash
cargo run -- send --model gpt-4 "Explain quantum computing in simple terms"
```

### Compare responses from multiple models
```bash
cargo run -- compare --models gpt-4,claude,gpt-3.5 "What is the best way to learn Rust?"
```

### Select a model based on strategy
```bash
cargo run -- select fastest "Write a hello world function in Rust"
cargo run -- select capable "Explain the borrow checker"
```

## Project Structure

```
src/
├── main.rs          # CLI interface and command handling
├── lib.rs           # Module declarations
├── client.rs        # HTTP client for Anannas API
├── types.rs         # Data structures (requests, responses, models)
├── error.rs         # Custom error types
└── aggregator.rs    # Core logic for switching/comparing models
```

## Key Rust Concepts Demonstrated

- **Async/Await**: Using `tokio` for concurrent API requests
- **Error Handling**: Custom error types with `thiserror`
- **Traits**: `From` conversions, `Display`, `Error`
- **Ownership**: Cloning vs borrowing in async contexts
- **Modules**: Organizing code into logical units
- **CLI Parsing**: Using `clap` for command-line arguments
- **Environment Variables**: Loading secrets from `.env`
- **JSON Serialization**: Using `serde` for API communication

## Next Steps

1. Implement the `select_model()` function in `src/aggregator.rs` (look for `TODO(human)`)
2. Add streaming support for real-time responses
3. Implement caching to reduce API calls
4. Add conversation history support
5. Create integration tests

## Learning Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Async Book](https://rust-lang.github.io/async-book/)
- [Anannas API Docs](https://docs.anannas.ai/)

## License

MIT
