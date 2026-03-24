# Changelog

All notable changes to ECHOCHAMBER will be documented in this file.

## [0.1.0] - 2024-XX-XX

### Added
- Initial release
- Core CLI structure with clap
- SQLite storage layer for documents, code files, patterns
- Vector store foundation (placeholder implementation)
- Codebase ingestion for Rust, Python, JavaScript/TypeScript, Go
- Document parsing for Markdown, text files
- Personality extraction engine
- Basic responder with system prompt generation
- Proxy server foundation (axum-based)
- Request interceptor for context injection
- Export/purge commands for data management
- Comprehensive README with privacy-first messaging
- Git repository ready for open source

### Features
- `echochamber learn` - Ingest codebases and documents
- `echochamber ask` - Query your AI twin
- `echochamber proxy` - Intercept AI tool calls
- `echochamber replay` - Activity reconstruction
- `echochamber init` - Initialize new instance
- `echochamber export` - Export all data
- `echochamber purge` - Delete all data

### Technical
- Rust 1.75+ required
- Tokio async runtime
- SQLx for database operations
- Axum for proxy server
- Serde for serialization

### Privacy
- 100% local by default
- Optional encrypted sync (not yet implemented)
- Full data export capability
- One-command data deletion
