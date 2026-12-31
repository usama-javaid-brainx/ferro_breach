#!/bin/sh
# Everything that must pass before a commit. Unfinished exercises are skipped.
set -e
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
if command -v cargo-audit >/dev/null; then
    cargo audit
else
    echo "Skipped: known weak packages. Install it with: cargo install cargo-audit --locked"
fi
echo "All checks passed"
