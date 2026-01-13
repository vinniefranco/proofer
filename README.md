# Proofer

A desktop application that uses OpenAI's GPT API to automatically rewrite and polish text. It transforms your input into more professional, cohesive versions while maintaining the original meaning and tone.

## Features

- **AI-Powered Rewriting** - Uses GPT-4o-mini for efficient text improvement
- **Clean Desktop UI** - Built with Iced, featuring a Tokyo Night theme
- **Clipboard Integration** - One-click copy of rewritten text
- **Secure API Key Storage** - Keys stored locally in your config directory
- **Non-blocking Processing** - UI remains responsive during API calls

## Tech Stack

- **Rust** - Core language
- **Iced** - Cross-platform GUI framework
- **reqwest** - HTTP client for OpenAI API
- **tokio** - Async runtime

## Installation

### Prerequisites

- Rust and Cargo installed
- An OpenAI API key ([get one here](https://platform.openai.com/api-keys))

### Build & Run

```bash
# Build and run in release mode
cargo run --release
```

Or with Nix:

```bash
nix build
./result/bin/proofer
```

## Usage

1. Launch the application
2. Click **Settings** and enter your OpenAI API key, then click **Save**
3. Paste or type text in the input area
4. Click **Rewrite** to process your text
5. Click **Copy** to copy the result to your clipboard

## Project Structure

```
src/
├── main.rs    # Entry point
├── app.rs     # Application state and logic
├── ui.rs      # UI layout and components
├── api.rs     # OpenAI API integration
└── config.rs  # Settings management
```

## Development

Run tests:

```bash
cargo test
```

## License

MIT
