#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORLD="${1:-W01}"
NEXT_WORLD="${2:-W02}"
SEED="${3:-5}"
SAVE_DIR="${4:-}"
ARGS=(--world "$WORLD" --next-world "$NEXT_WORLD" --seed "$SEED")
if [[ -n "$SAVE_DIR" ]]; then ARGS+=(--save-dir "$SAVE_DIR"); fi
cd "$ROOT"
cargo run --offline --manifest-path tools/playthrough/Cargo.toml -- "${ARGS[@]}"
