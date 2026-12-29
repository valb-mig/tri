#!/usr/bin/env bash
set -euo pipefail

repo=valb-mig/tri
pack=tri-linux-x86_64.tar.gz
prefix=$HOME/.local
bin=$prefix/bin/tri
entry=$prefix/share/applications/tri.desktop
theme=$prefix/share/icons/hicolor
icon=$theme/scalable/apps/io.github.valb-mig.tri.svg
data=${XDG_DATA_HOME:-$HOME/.local/share}/tri
work=
live=
[ ! -t 1 ] || [ -n "${NO_COLOR:-}" ] || live=1

paint() {
  if [ -n "$live" ]; then printf '\033[%sm%s\033[0m' "$1" "$2"; else printf '%s' "$2"; fi
}

die() {
  printf 'tri: %s\n' "$*" >&2
  exit 1
}

need() {
  local tool
  for tool in "$@"; do
    command -v "$tool" >/dev/null || die "falta o comando $tool. Instale e rode de novo."
  done
}

banner() {
  if [ -n "$live" ]; then
    printf '\033[38;2;124;159;247m'
    cat <<'ART'

    _        _
   | |_ _ __(_)
   | __| '__| |
   | |_| |  | |
    \__|_|  |_|
ART
    printf '\033[0m\n'
  fi
  printf '  %s\n' "$1"
  [ -z "$live" ] || echo
}

step() {
  local label=$1 pid spin="|/-\\" turn=0
  shift
  if [ -z "$live" ]; then
    printf '  %s\n' "$label"
    "$@" >"$work/log" 2>&1 || { cat "$work/log" >&2; die "parou em: $label."; }
    return
  fi
  "$@" >"$work/log" 2>&1 &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    printf '\r  %s  %s' "${spin:turn++%4:1}" "$label"
    sleep 0.1
  done
  if wait "$pid"; then
    printf '\r  %s %s\n' "$(paint 32 ok)" "$label"
  else
    printf '\r  %s  %s\n' "$(paint 31 x)" "$label"
    cat "$work/log" >&2
    die "parou em: $label."
  fi
}

latest() {
  curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$repo/releases/latest"
}

download() {
  local bar=-sS
  [ -z "$live" ] || bar=--progress-bar
  printf '  Baixando\n'
  curl -fL "$bar" "https://github.com/$repo/releases/download/$1/$pack" -o "$work/$pack" ||
    die 'não deu para baixar. Confira a internet e rode de novo.'
}

place() {
  install -Dm755 "$work/tri/tri" "$bin"
}

enlist() {
  sed "s#__BIN__#$bin#" "$work/tri/tri.desktop" | install -Dm644 /dev/stdin "$entry"
  install -Dm644 "$work/tri/tri.svg" "$icon"
  touch "$theme"
  refresh
}

refresh() {
  if command -v update-desktop-database >/dev/null; then
    update-desktop-database "$(dirname "$entry")" || true
  fi
}

manager() {
  local id
  id=$(. /etc/os-release 2>/dev/null && echo "${ID:-} ${ID_LIKE:-}")
  case "$id" in
    *arch*) echo 'sudo pacman -S' ;;
    *debian* | *ubuntu*) echo 'sudo apt install' ;;
    *fedora* | *rhel*) echo 'sudo dnf install' ;;
  esac
}

packages() {
  case "$(manager)" in
    *pacman*) echo 'libxcb libxkbcommon libxkbcommon-x11 vulkan-icd-loader' ;;
    *apt*) echo 'libxcb1 libxcb-xkb1 libxkbcommon0 libxkbcommon-x11-0 libvulkan1' ;;
    *dnf*) echo 'libxcb libxkbcommon libxkbcommon-x11 vulkan-loader' ;;
  esac
}

lacks() {
  local missing
  missing=$(ldd "$bin" 2>&1 | grep 'not found' || true)
  case "$missing" in
    *GLIBC*) printf '\nFalta uma glibc mais nova: o tri precisa da 2.39 (Ubuntu 24.04, Fedora 40, Arch).\n' >&2 ;;
    ?*)
      printf '\nFalta no sistema:\n%s\n' "$missing" >&2
      [ -z "$(manager)" ] || printf 'Instale com:\n  %s\n' "$(manager) $(packages)" >&2
      ;;
  esac
  command -v git >/dev/null && return
  printf '\nFalta o git, na versão 2.38 ou mais nova.\n' >&2
  [ -z "$(manager)" ] || printf 'Instale com:\n  %s\n' "$(manager) git" >&2
}

add() {
  local here root tag version
  [ "$(uname -sm)" = "Linux x86_64" ] || die 'só há versão para Linux x86_64.'
  need tar install sed
  here=$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)
  if [ -f "$here/pack.sh" ] && [ -f "$here/../Cargo.toml" ]; then
    root=$(cd "$here/.." && pwd)
    need just
    version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)
    banner "tri $version, deste repositório"
    just --justfile "$root/justfile" build
    step Empacotando "$root/deploy/pack.sh"
    cp "$root/release/$pack" "$work/$pack"
  else
    need curl
    tag=$(latest) || die 'não deu para falar com o GitHub. Confira a internet e rode de novo.'
    tag=${tag##*/}
    banner "tri ${tag#v}"
    download "$tag"
  fi
  step Extraindo tar -xzf "$work/$pack" -C "$work"
  step Instalando place
  step 'Criando a entrada no menu' enlist
  printf '\nPronto. Abra o tri pelo menu de aplicativos ou rode: tri\n'
  lacks
  case ":$PATH:" in
    *":$prefix/bin:"*) ;;
    *) printf '\nPara usar o comando tri, ponha %s no PATH.\n' "$prefix/bin" >&2 ;;
  esac
}

erase() {
  rm -f "$bin" "$entry" "$icon" "$data/frame.json"
  [ ! -d "$data" ] || rmdir --ignore-fail-on-non-empty "$data"
  refresh
}

remove() {
  [ -e "$bin" ] || [ -e "$entry" ] || die 'não achei o tri instalado.'
  banner 'Desinstalando o tri'
  step Removendo erase
  printf '\ntri removido. Seus repos e worktrees continuam como estavam.\n'
}

main() {
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  case "${1:-}" in
    '') add ;;
    --remove) remove ;;
    *) die "não conheço $1. Use --remove para desinstalar." ;;
  esac
}

main "$@"
