#!/bin/bash
# Build script for ECHOCHAMBER

set -e

echo "🔨 Building ECHOCHAMBER..."

# Check Rust version
RUST_VERSION=$(rustc --version | cut -d' ' -f2)
echo "  Rust version: $RUST_VERSION"

# Format code
echo "  Formatting code..."
cargo fmt

# Run clippy
echo "  Running clippy..."
cargo clippy -- -D warnings

# Build
echo "  Building release binary..."
cargo build --release

echo ""
echo "✅ Build complete!"
echo "   Binary: target/release/echochamber"
echo ""
echo "Install with: cargo install --path ."
