# Arch Linux setup

My notes and an install script for a fresh Arch-based system: the packages I use, the AUR helper, networking, pacman tweaks and a few fun extras.

For a complete Hyprland desktop, use [hyprready](../README.md). This script is separate and does not need it.

Works on:

- [Arch Linux](https://archlinux.org/download/) – the base, everything from scratch
- [CachyOS](https://cachyos.org/download/) – Arch with an optimised kernel and packages, graphical installer
- [EndeavourOS](https://endeavouros.com/) – close to plain Arch, friendly installer

The official documentation is the [Arch Wiki](https://wiki.archlinux.org/). When something here and the wiki disagree, the wiki wins.

## Quick start

```bash
git clone https://github.com/Botirocky/hyprready.git
cd hyprready/setup
./install.sh --dry-run all --tweaks
./install.sh all --tweaks
```

The first line only prints the commands. Run it as your normal user; it calls `sudo` itself. It updates the system first (`pacman -Syu`), then installs only what is missing (`--needed`).

### Groups

| Group | What | Packages |
|---|---|---|
| `base` | terminal, editors, shell, network, browser | [packages/base.txt](packages/base.txt) |
| `apps` | Discord, VirtualBox, Wine, qFlipper, Raspberry Pi Imager, Kvantum, Satty, Ghostty | [packages/apps.txt](packages/apps.txt) |
| `fun` | cava, cmatrix, cowsay, macchina, uwufetch | [packages/fun.txt](packages/fun.txt) |
| `pentest` | nmap, John the Ripper, WPScan, Wifite, Tor | [packages/pentest.txt](packages/pentest.txt) |
| `aur` | pamac, Mullvad VPN, pokego, VS Code (installs `yay` first) | [packages/aur.txt](packages/aur.txt) |
| `all` | `base apps fun aur` | |

`pentest` is never part of `all`: ask for it by name, and only use those tools on networks and machines you own or have written permission to test.

### Options

| Option | Effect |
|---|---|
| `--tweaks` | pacman colours, `ILoveCandy`, parallel downloads; enables NetworkManager. Backs up `/etc/pacman.conf` to `pacman.conf.bak` |
| `--minegrub` | installs the [Minegrub](https://github.com/Lxtharia/minegrub-theme) boot menu theme. Backs up `/etc/default/grub` to `grub.bak` |
| `--yes` | no confirmation questions from pacman / yay |
| `--dry-run` | prints every command, changes nothing |
| `--list` | shows the packages in each group |

Want a different set? Edit the `.txt` files: one package per line.

## Doing it by hand

### Wi-Fi from the install ISO (iwctl)

Replace `DEVICE` with your card (usually `wlan0`) and `SSID` with the network name.

```bash
iwctl
device list
station DEVICE scan
station DEVICE get-networks
station DEVICE connect SSID
quit
```

### NetworkManager on the installed system

```bash
sudo pacman -S networkmanager
sudo systemctl enable --now NetworkManager.service
nmcli device wifi list
nmcli device wifi connect SSID --ask
```

To turn it off again:

```bash
sudo systemctl disable --now NetworkManager.service
```

### yay (AUR helper)

The [AUR](https://aur.archlinux.org/) holds community packages that are not in the official repos. `yay` builds and installs them.

```bash
sudo pacman -S --needed git base-devel
git clone https://aur.archlinux.org/yay-bin.git
cd yay-bin
makepkg -si
```

Then, as your normal user (never with `sudo`), for example pamac (graphical package manager), Mullvad VPN and VS Code:

```bash
yay -S pamac-aur mullvad-vpn-bin visual-studio-code-bin
```

AUR packages are written by users: read the PKGBUILD before you install something unfamiliar.

### pacman tweaks

```bash
sudo nano /etc/pacman.conf
```

Under `[options]`:

- remove the `#` in front of `Color`
- add a line `ILoveCandy` below it (Pac-Man progress bar)
- remove the `#` in front of `ParallelDownloads = 5`

Faster mirrors (plain Arch):

```bash
sudo reflector --latest 20 --protocol https --sort rate --save /etc/pacman.d/mirrorlist
```

### Shell

fish is in `base`. To make it your login shell:

```bash
chsh -s /usr/bin/fish
```

Prefer bash? [Oh My Bash](https://github.com/ohmybash/oh-my-bash):

```bash
bash -c "$(curl -fsSL https://raw.githubusercontent.com/ohmybash/oh-my-bash/master/tools/install.sh)"
```

A greeting in every new terminal: add one of these to the end of `~/.bashrc` (bash) or `~/.config/fish/config.fish` (fish):

```bash
fastfetch
pokego --random 1 --no-title
```

[FastCat](https://github.com/m3tozz/FastCat) adds themes for fastfetch ([gallery](https://m3tozz.github.io/FastCat-Themes/)):

```bash
git clone --depth 1 https://github.com/m3tozz/FastCat.git
cd FastCat
bash ./fastcat.sh --shell
```

### Minegrub (Minecraft boot menu)

Only for systems that boot with GRUB (`ls /boot/grub` shows files). `./install.sh --minegrub` does the same.

```bash
git clone https://github.com/Lxtharia/minegrub-theme
cd minegrub-theme
sudo cp -r ./minegrub /boot/grub/themes/
sudo nano /etc/default/grub
```

Set the theme line, then save:

```
GRUB_THEME="/boot/grub/themes/minegrub/theme.txt"
```

```bash
sudo grub-mkconfig -o /boot/grub/grub.cfg
```

### Snap

Only for apps that are neither in the repos nor in the AUR.

```bash
yay -S snapd
sudo systemctl enable --now snapd.socket
sudo systemctl enable --now snapd.apparmor.service
sudo ln -s /var/lib/snapd/snap /snap
```

Log out and back in, then test it:

```bash
sudo snap install hello-world
hello-world
```

### Fun

![fun apps](https://github.com/user-attachments/assets/d9176caf-9c56-44bc-8609-7698162833af)

```bash
cmatrix
cava
cowsay "hello arch"
uwufetch
```

## When something breaks

| Problem | Fix |
|---|---|
| `invalid or corrupted package (PGP signature)` | `sudo pacman -Sy archlinux-keyring && sudo pacman -Syu` |
| `unable to lock database` | another pacman is running; if not, `sudo rm /var/lib/pacman/db.lck` |
| no internet after install | `sudo systemctl enable --now NetworkManager.service` |
| VirtualBox: kernel driver not installed | install the host modules for your kernel (`virtualbox-host-dkms` + `linux-headers`), then reboot |
| GRUB theme not showing | check the `GRUB_THEME` path, rerun `grub-mkconfig` |

Read the [Arch news](https://archlinux.org/news/) before big updates: manual steps are announced there.
