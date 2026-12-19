#!/usr/bin/env bash
# Local equivalent of the CI gates (see .github/workflows/ci.yml).
# Run from the repository root:  bash scripts/check-all.sh
set -euo pipefail

cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# Codegen-mode examples (interpreted-only apps excluded, see docs/FEATURE_MATRIX.md)
for example in hello-world counter styling theming todo-app; do
    cargo check -p "$example" --no-default-features --features codegen --locked
done

cargo run -p dampen-cli --locked --quiet -- check --input examples/flagship-admin/src/ui

echo "All gates passed."
