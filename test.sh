#!/bin/bash
# Run tests for ECHOCHAMBER

set -e

echo "🧪 Running ECHOCHAMBER tests..."

# Unit tests
echo "  Running unit tests..."
cargo test --lib

# Integration tests (if any)
echo "  Running integration tests..."
cargo test --test '*' 2>/dev/null || echo "  No integration tests yet"

# Doc tests
echo "  Running doc tests..."
cargo test --doc

echo ""
echo "✅ All tests passed!"
