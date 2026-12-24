# hyprready

**From a bare Arch install to a finished Hyprland desktop, on one screen.** By [Botirocky](https://github.com/Botirocky).

![The hyprready desktop](docs/desktop.png)

hyprready looks at your computer, lets you choose what you want, shows exactly what it will do, and then does it. You get a themed desktop with a bar, app launcher, notifications, lock screen, clipboard history, screenshots, sound, Wi-Fi and a login screen.

- **Fits your hardware.** Finds AMD, Intel and NVIDIA graphics, laptop batteries and Bluetooth, and picks the packages for them.
- **Official packages only.** hyprready installs nothing from the AUR.
- **Leaves working things alone.** Your current login screen, network service, power manager and NVIDIA driver stay.
- **Can be undone.** Every configuration file it replaces is backed up. `hyprready --restore` brings them back.
- **Uses the Lua config** that current Hyprland versions expect.

## Install

You need Arch Linux or a system based on it, such as CachyOS or EndeavourOS, a 64-bit x86 computer, and a normal user with `sudo`.

```sh
curl -fsSL https://raw.githubusercontent.com/Botirocky/hyprready/main/install.sh | bash
```

This downloads the program to `~/.local/bin/hyprready`, checks its SHA-256 checksum and opens the options screen. Nothing on your system changes until you confirm the review page.

To build it yourself:

```sh
git clone https://github.com/Botirocky/hyprready
cd hyprready
cargo run --release
```

## Options

| Group | What you can choose |
| --- | --- |
| Look | Catppuccin, Tokyo Night, Nord or Gruvbox; keyboard layout |
| Apps | kitty or foot; Thunar, Nautilus or Dolphin; Firefox, Chromium or none; fish or zsh; media viewers |
| Extras | Gaming (Steam, GameMode, MangoHud, Gamescope), developer tools, Flatpak, Asian fonts |
| System | NVIDIA driver, automatic lock, Bluetooth, printing, power profiles, firewall |

Options that do not apply to your computer are hidden. `hyprready --list` prints the ones that do.

### Without the options screen

```sh
hyprready --dry-run
hyprready --yes --set theme=nord --set gaming=on
```

`--dry-run` prints every command and changes nothing. `--yes` installs without asking. `--configs-only` writes the configuration and installs no packages.

## First shortcuts

| Keys | Action |
| --- | --- |
| `Super` + `/` | Show all shortcuts |
| `Super` + `Return` | Terminal |
| `Super` + `Space` | App launcher |
| `Super` + `E` / `B` | Files / browser |
| `Super` + `Q` | Close window |
| `Super` + `1`–`0` | Switch workspace, add `Shift` to move the window |
| `Super` + `C` | Clipboard history |
| `Super` + `Shift` + `S` | Screenshot an area |
| `Super` + `Escape` | Lock, suspend, log out, restart or shut down |

![The lock screen](docs/lock.png)

## Your own settings

Put them in `~/.config/hypr/user.lua`. It loads last, and hyprready never overwrites it. For example, a 144 Hz monitor:

```lua
hl.monitor({ output = "DP-1", mode = "2560x1440@144", position = "0x0", scale = 1 })
```

## Undo

```sh
hyprready --restore
```

This restores the configuration files from before the last run. Run it again to go back one more. Backups are in `~/.local/state/hyprready/backups`. Installed packages and enabled services stay.

## More apps and Arch notes

The [`setup`](setup/README.md) folder has a separate script for everything besides the desktop: package groups (apps, fun, pentest, AUR), pacman tweaks and the Minegrub boot menu. Its guide also covers Wi-Fi from the install ISO, `yay`, Snap and common errors.

```sh
git clone https://github.com/Botirocky/hyprready
cd hyprready/setup
./install.sh --dry-run all --tweaks
./install.sh all --tweaks
```

The first script line only prints the commands. Unlike hyprready, the `aur` group, which is part of `all`, installs packages from the AUR.

## Good to know

- Installing runs a full system update (`pacman -Syu`), because Arch does not support partial upgrades.
- NVIDIA cards older than the GTX 16 series need a legacy driver from the AUR. hyprready tells you and does not install it.
- The login screen may show `us` until you press the first key. What you type already uses the layout you chose.
- If iwd, systemd-networkd, dhcpcd or ConnMan manages your network, NetworkManager is not installed.

## License

[MIT](LICENSE)
