#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
out=$root/release
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

mkdir -p "$out" "$stage/tri"
cp "$root/target/release/tri" "$root/deploy/tri.desktop" "$stage/tri/"
cp "$root/assets/logo/icon.svg" "$stage/tri/tri.svg"
tar -czf "$out/tri-linux-x86_64.tar.gz" -C "$stage" tri
cp "$root/deploy/install.sh" "$out/install.sh"

previous=$(git -C "$root" describe --tags --abbrev=0 2>/dev/null || true)
{
  echo '```sh'
  echo 'curl -fsSL https://github.com/valb-mig/tri/releases/latest/download/install.sh | bash'
  echo '```'
  echo
  echo '## Mudanças'
  echo
  git -C "$root" log --no-merges --pretty='- %s' ${previous:+$previous..HEAD}
} > "$out/notes.md"
