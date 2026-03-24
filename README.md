![ECHOCHAMBER Banner](assets/banner.png)

# 🧠 ECHOCHAMBER

> **Your Personal AI Twin**

ECHOCHAMBER learns from your code, documents, and decisions to create an AI that responds in *your* voice, using *your* patterns, and referencing *your* past choices.

---

## 🔒 Privacy Promise

**100% Local. Always.**

- ✅ All data stored locally on your machine
- ✅ No cloud services required
- ✅ No data ever leaves your device unless you explicitly choose to sync
- ✅ Full data export at any time
- ✅ One command to delete everything

We believe your AI twin should be *yours* — not a product to be harvested for training data.

---

## ✨ Features

### `echochamber learn --from ./codebase --from notion`

Ingests multiple data sources and builds your knowledge graph:
- **Codebases** - Extracts patterns, naming conventions, architectural preferences
- **Documents** - Learns your writing style, vocabulary, explanation depth
- **Notion** - Imports your notes, decisions, and documentation
- **Custom sources** - Extensible pipeline for any data source

### `echochamber ask "how should I refactor this?"`

Your AI twin answers in *your* voice:
- Uses your coding patterns and conventions
- References your past architectural decisions
- Matches your communication style (formal/casual, verbose/concise)
- Provides examples in your preferred languages

### `echochamber proxy --to claude`

Transparently intercepts AI tool calls:
- Works with Claude, OpenAI, Ollama, and more
- Injects your context automatically
- Existing workflows unchanged
- Your AI twin "ghostwrites" for you

### `echochamber replay "what did I work on Tuesday?"`

Time-travel through your knowledge:
- Activity reconstruction
- Decision audit trail
- Pattern evolution tracking
- "Why did I choose X over Y?"

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                        ECHOCHAMBER                          │
├─────────────────────────────────────────────────────────────┤
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐    │
│  │  LEARN   │  │   ECHO   │  │  PROXY   │  │  MEMORY  │    │
│  │          │  │          │  │          │  │          │    │
│  │ codebase │  │personality│  │interceptor│  │ sqlite   │    │
│  │documents │  │responder  │  │  server  │  │ vectors  │    │
│  │ knowledge│  │          │  │          │  │          │    │
│  │  graph   │  │          │  │          │  │          │    │
│  └────┬─────┘  └────┬─────┘  └────┬─────┘  └────┬─────┘    │
│       │             │             │             │           │
│       └─────────────┴─────────────┴─────────────┘           │
│                         │                                   │
│                    ┌────┴────┐                              │
│                    │  Local  │                              │
│                    │   LLM   │ (Ollama / local-ai)          │
│                    └─────────┘                              │
└─────────────────────────────────────────────────────────────┘
```

---

## 📦 Installation

### Prerequisites

- [Rust](https://rustup.rs/) (1.75+)
- [Ollama](https://ollama.ai) (for local LLM)
- SQLite (included on most systems)

### From Source

```bash
git clone https://github.com/echochamber/echochamber
cd echochamber
cargo build --release

# Install to your PATH
cargo install --path .
```

### Quick Start

```bash
# Initialize a new echochamber instance
echochamber init

# Learn from your code
echochamber learn --from ~/projects/my-codebase

# Learn from documents
echochamber learn --from ~/notes --from ~/blog

# Ask your AI twin
echochamber ask "How do I structure a Rust project?"

# Start proxy mode
echochamber proxy --port 3000
```

---

## 🎓 Usage

### Learning

```bash
# Learn from a codebase
echochamber learn --from ./src

# Learn multiple sources
echochamber learn --from ./code --from ./docs --from ~/notion-export

# Force re-learn (ignore cache)
echochamber learn --from ./src --force

# Include/exclude patterns
echochamber learn --from ./src --include "*.rs" --exclude "*_test.rs"
```

### Asking

```bash
# Simple question
echochamber ask "What's my preferred error handling pattern?"

# With context
echochamber ask "How should I refactor this?" --context ./src/main.rs

# Show reasoning
echochamber ask "Why async?" --explain

# More examples
echochamber ask "Explain this" --examples 10
```

### Proxy Mode

```bash
# Start proxy
echochamber proxy --port 3000

# Configure Claude Desktop
cat ~/.config/claude/config.json
{
  "apiEndpoint": "http://localhost:3000/v1"
}

# Or use with OpenAI-compatible tools
export OPENAI_API_BASE=http://localhost:3000/v1
```

### Replay

```bash
# Query your history
echochamber replay "what did I work on last week?"

# Date range
echochamber replay "architecture decisions" --range "2024-01-01 to 2024-03-01"

# Detailed view
echochamber replay "error handling patterns" --detailed
```

---

## ⚙️ Configuration

Create `echochamber.toml` in your project root:

```toml
[data]
path = "./data"

[llm]
provider = "ollama"  # or "local-ai"
model = "llama2"
url = "http://localhost:11434"

[vector]
provider = "local"  # or "qdrant", "milvus"
dimension = 768

[sync]
enabled = false
encrypt = true
key_path = "~/.echochamber/sync.key"
```

---

## ☁️ Optional Cloud Sync

While ECHOCHAMBER is designed to be local-first, you can optionally enable encrypted sync:

```bash
# Enable sync
echochamber config set sync.enabled true
echochamber config set sync.provider s3  # or gdrive, dropbox

# Your data is encrypted with your key before leaving your machine
echochamber config set sync.encrypt true
echochamber sync
```

**Remember:** Sync is opt-in. Your data stays local by default.

---

## 📊 Data Export & Deletion

```bash
# Export all your data (JSON format)
echochamber export --format json --output my-echochamber-data.json

# Export as CSV
echochamber export --format csv --output export/

# Delete everything (irreversible)
echochamber purge --force
```

---

## 🛠️ Development

```bash
# Run tests
cargo test

# Run with logging
RUST_LOG=debug cargo run -- ask "test question"

# Build release
cargo build --release
```

---

## 🗺️ Roadmap

- [x] Core CLI structure
- [x] SQLite storage layer
- [x] Vector search foundation
- [x] Codebase ingestion (Rust, Python, JS/TS, Go)
- [x] Document parsing (Markdown, text)
- [x] Personality extraction
- [x] Basic proxy mode
- [ ] Tree-sitter integration for AST parsing
- [ ] Full Qdrant/Milvus vector backend
- [ ] Notion API integration
- [ ] GitHub integration
- [ ] VS Code extension
- [ ] Encrypted sync implementations

---

## 🤝 Contributing

Contributions welcome! Please read our [Contributing Guide](CONTRIBUTING.md).

---

## 📄 License

MIT License - See [LICENSE](LICENSE) for details.

---

## 🙏 Acknowledgments

Built with:
- [Rust](https://www.rust-lang.org/)
- [Tokio](https://tokio.rs/)
- [SQLx](https://github.com/launchbadge/sqlx)
- [Ollama](https://ollama.ai/)
- [Qdrant](https://qdrant.tech/)

---

**Your AI twin is waiting. What will you teach it?** 🧠✨
