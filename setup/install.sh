#!/usr/bin/env bash
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GROUPS_ALL=(base apps fun pentest aur)
DRY=0
YES=()
TWEAKS=0
MINEGRUB=0
selected=()

usage() {
    cat <<EOF
Usage: ./install.sh [groups...] [options]

Groups (see packages/*.txt):
  base      terminal, editors, shell, network, browser
  apps      desktop apps (Discord, VirtualBox, Wine, qFlipper...)
  fun       cava, cmatrix, cowsay, fetch tools
  pentest   nmap, john, wpscan, wifite, tor (only on networks you own or may test)
  aur       AUR packages, installs yay first if missing
  all       base apps fun aur (pentest stays opt-in)

Options:
  --tweaks    pacman colors, ILoveCandy, parallel downloads; enable NetworkManager
  --minegrub  install the Minecraft GRUB theme (GRUB only)
  --yes       do not ask pacman/yay questions
  --dry-run   print what would run, change nothing
  --list      show the packages in every group
  -h, --help  this text
EOF
}

say() { printf '\e[36m==>\e[0m %s\n' "$*"; }
die() { printf '\e[31merror:\e[0m %s\n' "$*" >&2; exit 1; }

run() {
    if (( DRY )); then
        printf '   '; printf '%q ' "$@"; printf '\n'
    else
        "$@"
    fi
}

packages() { grep -v '^\s*$' "$DIR/packages/$1.txt"; }

list_groups() {
    for g in "${GROUPS_ALL[@]}"; do
        printf '\e[1m%s\e[0m: ' "$g"
        packages "$g" | tr '\n' ' '
        printf '\n'
    done
}

ensure_yay() {
    command -v yay >/dev/null && return
    say "installing yay (AUR helper)"
    run sudo pacman -S --needed "${YES[@]}" git base-devel
    local tmp
    tmp="$(mktemp -d)"
    run git clone --depth 1 https://aur.archlinux.org/yay-bin.git "$tmp/yay-bin"
    if (( DRY )); then
        printf '   cd %q && makepkg -si\n' "$tmp/yay-bin"
    else
        (cd "$tmp/yay-bin" && makepkg -si "${YES[@]}")
    fi
    rm -rf "$tmp"
}

install_group() {
    local g=$1
    mapfile -t pkgs < <(packages "$g")
    say "$g: ${#pkgs[@]} packages"
    if [[ $g == aur ]]; then
        ensure_yay
        run yay -S --needed "${YES[@]}" "${pkgs[@]}"
    else
        run sudo pacman -S --needed "${YES[@]}" "${pkgs[@]}"
    fi
}

pacman_tweaks() {
    local conf=/etc/pacman.conf
    say "pacman.conf: Color, ILoveCandy, ParallelDownloads (backup: $conf.bak)"
    run sudo cp -n "$conf" "$conf.bak"
    run sudo sed -i -e 's/^#Color/Color/' -e 's/^#ParallelDownloads/ParallelDownloads/' "$conf"
    if ! grep -q '^ILoveCandy' "$conf"; then
        run sudo sed -i '/^Color/a ILoveCandy' "$conf"
    fi
    say "enabling NetworkManager"
    run sudo systemctl enable --now NetworkManager.service
}

minegrub() {
    [[ -d /boot/grub ]] || die "/boot/grub not found: this system does not boot with GRUB"
    local grub=/etc/default/grub theme=/boot/grub/themes/minegrub/theme.txt tmp
    say "Minegrub theme (backup: $grub.bak)"
    tmp="$(mktemp -d)"
    run git clone --depth 1 https://github.com/Lxtharia/minegrub-theme.git "$tmp/minegrub-theme"
    run sudo mkdir -p /boot/grub/themes
    run sudo cp -r "$tmp/minegrub-theme/minegrub" /boot/grub/themes/
    run sudo cp -n "$grub" "$grub.bak"
    if grep -q '^#\?GRUB_THEME=' "$grub"; then
        run sudo sed -i "s|^#\?GRUB_THEME=.*|GRUB_THEME=\"$theme\"|" "$grub"
    else
        if (( DRY )); then
            printf '   echo GRUB_THEME="%s" | sudo tee -a %s\n' "$theme" "$grub"
        else
            echo "GRUB_THEME=\"$theme\"" | sudo tee -a "$grub" >/dev/null
        fi
    fi
    run sudo grub-mkconfig -o /boot/grub/grub.cfg
    rm -rf "$tmp"
}

(( $# )) || { usage; exit 0; }

while (( $# )); do
    case $1 in
        -h|--help) usage; exit 0 ;;
        --list) list_groups; exit 0 ;;
        --dry-run) DRY=1 ;;
        --yes) YES=(--noconfirm) ;;
        --tweaks) TWEAKS=1 ;;
        --minegrub) MINEGRUB=1 ;;
        all) selected+=(base apps fun aur) ;;
        base|apps|fun|pentest|aur) selected+=("$1") ;;
        *) die "unknown argument: $1 (see --help)" ;;
    esac
    shift
done

[[ $EUID -ne 0 ]] || die "run as your normal user, not root (sudo is used where needed)"
command -v pacman >/dev/null || die "pacman not found: this is for Arch-based systems"

if (( TWEAKS )); then pacman_tweaks; fi
if (( ${#selected[@]} )); then
    say "updating the system first (no partial upgrades)"
    run sudo pacman -Syu "${YES[@]}"
fi
declare -A done_groups=()
for g in base apps fun pentest aur; do
    for s in "${selected[@]}"; do
        if [[ $s == "$g" && -z ${done_groups[$g]:-} ]]; then
            install_group "$g"
            done_groups[$g]=1
        fi
    done
done
if (( MINEGRUB )); then minegrub; fi
say "done"
