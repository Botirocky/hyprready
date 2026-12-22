#!/usr/bin/env bash
set -euo pipefail

main() {
    local base=https://github.com/Botirocky/hyprready/releases/latest/download
    local target="$HOME/.local/bin/hyprready"
    [[ $(uname -m) == x86_64 ]] || { echo "hyprready needs a 64-bit x86 computer" >&2; exit 1; }
    [[ $EUID -ne 0 ]] || { echo "run this as your normal user, not root" >&2; exit 1; }
    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' EXIT
    curl -fsSL "$base/hyprready" -o "$tmp/hyprready"
    curl -fsSL "$base/hyprready.sha256" -o "$tmp/hyprready.sha256"
    (cd "$tmp" && sha256sum --quiet -c hyprready.sha256)
    install -Dm755 "$tmp/hyprready" "$target"
    echo "Installed $target"
    if (( $# )); then
        "$target" "$@"
    else
        "$target" < /dev/tty
    fi
}

main "$@"
