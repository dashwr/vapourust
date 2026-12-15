#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

export CARGO_BUILD_JOBS=6

step() {
  printf '\n=== %s ===\n' "$1"
}

step "1/4: format check (cargo fmt --all -- --check)"
cargo fmt --all -- --check

step "2/4: lint check (cargo clippy --workspace --all-targets -- -D warnings)"
cargo clippy --workspace --all-targets -- -D warnings

step "3/4: workspace tests (cargo test --workspace)"
cargo test --workspace

step "4/4: headless smoke test (VAPOURUST_TEST_MODE=1 cargo run -p vapourust-app)"
VAPOURUST_TEST_MODE=1 cargo run -p vapourust-app

printf '\nCI_LOCAL_PASS\n'
