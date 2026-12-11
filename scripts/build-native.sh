#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
work_root="${RUNNER_TEMP:-$(mktemp -d)}"
project="$work_root/skyglider"
artifact_dir="$repo_root/dist"

if [[ -e "$project" ]]; then
  echo "Refusing to overwrite existing temporary project: $project" >&2
  exit 1
fi

cargo horizon-mod new "$project" \
  --name "SkyGlider" \
  --template native \
  --horizon f1bb66f353cf67f2aa4665293fc75c8d91186fc7

install -D -m 644 "$repo_root/mod-src/src/lib.rs" "$project/src/lib.rs"
install -D -m 644 "$repo_root/mod-src/README.md" "$project/README.md"
cp -R "$repo_root/mod-src/assets/." "$project/assets/"
cp -R "$repo_root/mod-src/data/." "$project/data/"

(
  cd "$project"
  cargo fmt --all -- --check
  cargo test
  cargo horizon-mod check
  cargo horizon-mod build
)

mkdir -p "$artifact_dir"
install -m 0644 "$project/target/horizon-mod/skyglider.hmod" "$artifact_dir/skyglider.hmod"
printf 'Built artifact: %s\n' "$artifact_dir/skyglider.hmod"
