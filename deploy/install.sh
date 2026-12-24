#!/usr/bin/env bash
set -euo pipefail

repo=valb-mig/tri
pack=tri-linux-x86_64.tar.gz
prefix=$HOME/.local
bin=$prefix/bin/tri
entry=$prefix/share/applications/tri.desktop
theme=$prefix/share/icons/hicolor
icon=$theme/scalable/apps/io.github.valb-mig.tri.svg
here=$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

need() {
  for tool in "$@"; do
    command -v "$tool" >/dev/null || { echo "tri: falta $tool" >&2; exit 1; }
  done
}

need tar git
[ "$(uname -sm)" = "Linux x86_64" ] || { echo "tri: só há versão para Linux x86_64" >&2; exit 1; }

if [ -f "$here/pack.sh" ] && [ -f "$here/../Cargo.toml" ]; then
  root=$(cd "$here/.." && pwd)
  need just
  just --justfile "$root/justfile" build
  "$root/deploy/pack.sh"
  tar -xzf "$root/release/$pack" -C "$work" --strip-components=1
else
  need curl
  curl -fsSL "https://github.com/$repo/releases/latest/download/$pack" | tar -xz -C "$work" --strip-components=1
fi

install -Dm755 "$work/tri" "$bin"
sed "s#__BIN__#$bin#" "$work/tri.desktop" | install -Dm644 /dev/stdin "$entry"
install -Dm644 "$work/tri.svg" "$icon"
touch "$theme"
if command -v update-desktop-database >/dev/null; then
  update-desktop-database "$(dirname "$entry")" || true
fi

echo "tri instalado em $bin"
missing=$(ldd "$bin" 2>&1 | grep 'not found' || true)
[ -z "$missing" ] || printf 'tri: falta no sistema:\n%s\n' "$missing" >&2
case ":$PATH:" in
  *":$prefix/bin:"*) ;;
  *) echo "tri: ponha $prefix/bin no PATH para usar o comando tri" >&2 ;;
esac
