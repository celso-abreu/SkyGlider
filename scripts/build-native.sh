#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
artifact_dir="$repo_root/dist"

cd "$repo_root"
# Fetch the SDK pinned in horizon-mod.toml and validate the root Native project first.
cargo horizon-mod check
cargo fmt --all -- --check
cargo test
cargo horizon-mod build

mkdir -p "$artifact_dir"
install -m 0644 "$repo_root/target/horizon-mod/skyglider.hmod" "$artifact_dir/skyglider.hmod"
printf 'Built artifact: %s\n' "$artifact_dir/skyglider.hmod"
