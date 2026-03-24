# Contributing to ECHOCHAMBER

Thank you for your interest in contributing! This document provides guidelines for contributing to the project.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/echochamber`
3. Create a branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Run tests: `cargo test`
6. Commit: `git commit -m "Add your feature"`
7. Push: `git push origin feature/your-feature-name`
8. Open a Pull Request

## Code Style

- Follow standard Rust conventions (`cargo fmt`)
- Ensure `cargo clippy` passes without warnings
- Write tests for new functionality
- Document public APIs with rustdoc

## Testing

```bash
# Run all tests
cargo test

# Run with logging
RUST_LOG=debug cargo test

# Run specific test
cargo test test_name
```

## Pull Request Process

1. Update the README.md with details of changes if applicable
2. Update the CHANGELOG.md with your changes
3. Ensure all tests pass
4. Request review from maintainers

## Areas of Contribution

- **Language Support** - Add parsers for more programming languages
- **Document Formats** - Support PDF, Word, etc.
- **Vector Backends** - Implement Milvus, Weaviate integrations
- **LLM Providers** - Add support for more local LLMs
- **Sync Providers** - Implement encrypted sync for various cloud services
- **UI/UX** - TUI improvements, web interface

## Code of Conduct

- Be respectful and inclusive
- Welcome newcomers
- Focus on constructive feedback
- Respect privacy and security concerns

## Questions?

Open an issue or reach out to the maintainers.
