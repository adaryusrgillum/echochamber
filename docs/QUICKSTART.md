# Quick Start Guide

## Installation

### Prerequisites

1. **Install Rust**: https://rustup.rs/
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Install Ollama** (for local LLM): https://ollama.ai/
   ```bash
   # macOS/Linux
   curl -fsSL https://ollama.com/install.sh | sh
   
   # Windows: Download from https://ollama.ai/download
   ```

3. **Pull a model**:
   ```bash
   ollama pull llama2
   # or for better code understanding:
   ollama pull codellama
   ```

### Build ECHOCHAMBER

```bash
# Clone the repository
git clone https://github.com/echochamber/echochamber
cd echochamber

# Build release binary
cargo build --release

# Install to your PATH
cargo install --path .

# Verify installation
echochamber --version
```

## Your First Session

### 1. Initialize

```bash
# Create a new echochamber instance
echochamber init

# This creates:
# - echochamber.toml (config)
# - .gitignore
# - data/ directory
```

### 2. Learn from Your Code

```bash
# Point to your project
echochamber learn --from ~/projects/my-awesome-project

# You'll see progress:
# 🧠 Learning from your data sources...
#   Found 42 code files
#   Indexed src/main.rs (768 dimensions)
#   ...
# ✅ Learning complete!
```

### 3. Ask Your AI Twin

```bash
echochamber ask "What's my preferred way to handle errors?"

# Response:
# 🎯 Your AI Twin says:
# Based on my analysis of your Rust codebase, you consistently use 
# explicit error handling with Result types. You prefer the `?` 
# operator and custom error enums over panics or unwrap. This aligns 
# with your documented preference for snake_case naming and your 
# tendency toward robust error propagation.
```

### 4. Enable Proxy Mode (Optional)

```bash
# Start the proxy
echochamber proxy --port 3000

# In another terminal, configure Claude Desktop:
# Edit: ~/.config/claude/config.json
{
  "apiEndpoint": "http://localhost:3000/v1"
}

# Now Claude will use your AI twin's personality!
```

### 5. Explore Your History

```bash
# See what you've taught your twin
echochamber replay "what did I work on last week?"

# Query patterns
echochamber replay "show me architecture decisions"
```

## Next Steps

- **Learn more sources**: `echochamber learn --from ~/notes --from ~/blog`
- **Fine-tune personality**: Edit `echochamber.toml`
- **Export your data**: `echochamber export --output my-data.json`
- **Read the README**: More features and configuration options

## Troubleshooting

### "Ollama connection refused"
- Make sure Ollama is running: `ollama serve`
- Check URL in `echochamber.toml` matches your setup

### "Database locked"
- Only one echochamber process can access the DB at a time
- Wait for other commands to finish

### Slow ingestion
- Use `--exclude` to skip large directories
- Increase `max_file_size` in config if needed

## Tips

1. **Start small**: Learn one codebase first, then expand
2. **Regular updates**: Re-learn after major refactoring
3. **Backup**: Export periodically: `echochamber export --output backup-$(date +%Y%m%d).json`
4. **Privacy**: Review what's learned with `echochamber replay "show all files"`

Happy twinning! 🧠✨
