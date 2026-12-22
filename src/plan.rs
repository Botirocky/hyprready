use crate::detect::{Gpu, System};
use crate::options::Options;

pub struct Step {
    pub title: String,
    pub argv: Vec<String>,
    pub required: bool,
}

pub struct Plan {
    pub packages: Vec<&'static str>,
    pub kernel_headers: Vec<String>,
    pub before: Vec<Step>,
    pub after: Vec<Step>,
    pub notes: Vec<String>,
}

fn step(title: &str, required: bool, argv: &[&str]) -> Step {
    Step {
        title: title.into(),
        argv: argv.iter().map(|s| s.to_string()).collect(),
        required,
    }
}

const BASE: &[&str] = &[
    "hyprland", "hyprpaper", "hypridle", "hyprlock", "hyprpicker", "hyprpolkitagent",
    "xdg-desktop-portal-hyprland", "xdg-desktop-portal-gtk", "qt5-wayland", "qt6-wayland", "qt6ct",
    "waybar", "rofi", "mako", "libnotify", "hyprshot", "grim", "slurp", "wl-clipboard", "cliphist",
    "jq", "pipewire", "pipewire-pulse", "pipewire-alsa", "wireplumber", "rtkit", "pavucontrol", "playerctl",
    "brightnessctl", "ttf-jetbrains-mono-nerd", "noto-fonts", "noto-fonts-emoji",
    "papirus-icon-theme", "adw-gtk-theme", "nwg-look", "xdg-user-dirs", "unzip", "mesa",
];

const ENABLE_MULTILIB: &str = r"if grep -q '^#\[multilib\]' /etc/pacman.conf; then
sed -i '/^#\[multilib\]/,/^#Include/ s/^#//' /etc/pacman.conf
else
printf '\n[multilib]\nInclude = /etc/pacman.d/mirrorlist\n' >> /etc/pacman.conf
fi";

pub fn build(sys: &System, opts: &Options, user: &str, yes: bool) -> Plan {
    let mut packages = BASE.to_vec();
    let mut kernel_headers = Vec::new();
    let mut before = Vec::new();
    let mut after = Vec::new();
    let mut notes = Vec::new();
    let mut services: Vec<&str> = Vec::new();

    packages.push(match opts.text("terminal") {
        "foot" => "foot",
        _ => "kitty",
    });
    packages.extend_from_slice(match opts.text("files") {
        "nautilus" => &["nautilus", "gvfs", "gvfs-smb"][..],
        "dolphin" => &["dolphin", "ark", "kio-extras"][..],
        _ => &["thunar", "thunar-archive-plugin", "thunar-volman", "tumbler", "file-roller", "gvfs", "gvfs-smb"][..],
    });
    match opts.text("browser") {
        "firefox" => packages.push("firefox"),
        "chromium" => packages.push("chromium"),
        _ => {}
    }
    if opts.on("media") {
        packages.extend(["mpv", "imv", "zathura", "zathura-pdf-mupdf"]);
    }
    if opts.on("dev") {
        packages.extend(["git", "base-devel", "neovim", "github-cli", "ripgrep", "fd", "fzf", "btop"]);
    }
    if opts.on("cjk") {
        packages.push("noto-fonts-cjk");
    }

    let gaming = opts.on("gaming");
    if gaming {
        packages.extend(["steam", "gamemode", "mangohud", "lib32-mangohud", "gamescope", "lib32-mesa"]);
        if !sys.multilib {
            before.push(step("Back up pacman.conf", true,
                &["sudo", "cp", "-n", "/etc/pacman.conf", "/etc/pacman.conf.hyprready.bak"]));
            before.push(step("Turn on the multilib repository", true,
                &["sudo", "sh", "-c", ENABLE_MULTILIB]));
        }
    }

    for gpu in &sys.gpus {
        match gpu {
            Gpu::Amd => {
                packages.push("vulkan-radeon");
                if gaming {
                    packages.push("lib32-vulkan-radeon");
                }
            }
            Gpu::Intel => {
                packages.extend(["vulkan-intel", "intel-media-driver"]);
                if gaming {
                    packages.push("lib32-vulkan-intel");
                }
            }
            Gpu::NvidiaTuring => {
                if gaming && (opts.on("nvidia") || sys.installed.contains("nvidia-utils")) {
                    packages.push("lib32-nvidia-utils");
                }
            }
            Gpu::NvidiaOld if !sys.has_nvidia_driver() => notes.push(
                "This NVIDIA card needs a legacy driver from the AUR. hyprready leaves it on nouveau; see the Arch Wiki page 'NVIDIA'.".into(),
            ),
            _ => {}
        }
    }
    if opts.on("nvidia") {
        packages.extend(["nvidia-open-dkms", "nvidia-utils", "libva-nvidia-driver"]);
        kernel_headers = sys.kernels.iter().map(|k| format!("{k}-headers")).collect();
        after.push(step("Enable NVIDIA display support", true, &[
            "sudo", "sh", "-c",
            "echo 'options nvidia_drm modeset=1' > /etc/modprobe.d/hyprready-nvidia.conf",
        ]));
        if sys.mkinitcpio {
            after.push(step("Rebuild the boot image", true, &["sudo", "mkinitcpio", "-P"]));
        } else {
            notes.push("mkinitcpio was not found. Rebuild your initramfs before rebooting so the NVIDIA driver loads early.".into());
        }
    }

    match &sys.other_network {
        Some(name) => notes.push(format!(
            "{name} already manages your network, so NetworkManager is not installed. Wi-Fi stays as it is."
        )),
        None => {
            packages.extend(["networkmanager", "nm-connection-editor", "network-manager-applet"]);
            services.push("NetworkManager.service");
        }
    }
    if opts.on("bluetooth") {
        packages.extend(["bluez", "bluez-utils", "blueman"]);
        services.push("bluetooth.service");
    }
    if opts.on("printing") {
        packages.extend(["cups", "system-config-printer"]);
        services.push("cups.socket");
    }
    if opts.on("power") {
        packages.push("power-profiles-daemon");
        services.push("power-profiles-daemon.service");
    }
    match &sys.login_manager {
        Some(name) => notes.push(format!(
            "Your login screen ({name}) stays. Pick 'Hyprland' in its session menu."
        )),
        None => {
            packages.push("sddm");
            after.push(step("Set the keyboard layout of the login screen", false,
                &["sudo", "localectl", "--no-convert", "set-x11-keymap", opts.text("keyboard")]));
            after.push(step("Enable the login screen", true, &["sudo", "systemctl", "enable", "sddm.service"]));
        }
    }
    for unit in services {
        after.push(step(&format!("Start {unit}"), false, &["sudo", "systemctl", "enable", "--now", unit]));
    }

    if opts.on("firewall") {
        packages.push("ufw");
        if sys.ssh_server {
            after.push(step("Keep SSH reachable", true, &["sudo", "ufw", "allow", "ssh"]));
        }
        after.push(step("Block incoming connections", true, &["sudo", "ufw", "default", "deny", "incoming"]));
        after.push(step("Turn on the firewall from the next start", true,
            &["sudo", "sed", "-i", "s/^ENABLED=no/ENABLED=yes/", "/etc/ufw/ufw.conf"]));
        after.push(step("Start the firewall with the system", true, &["sudo", "systemctl", "enable", "ufw.service"]));
    }
    if opts.on("flatpak") {
        packages.push("flatpak");
        after.push(step("Add Flathub", false, &[
            "sudo", "flatpak", "remote-add", "--if-not-exists", "flathub",
            "https://dl.flathub.org/repo/flathub.flatpakrepo",
        ]));
    }
    let shell = match opts.text("shell") {
        "fish" => Some(("fish", "/usr/bin/fish")),
        "zsh" => Some(("zsh", "/usr/bin/zsh")),
        _ => None,
    };
    if let Some((name, path)) = shell {
        packages.push(name);
        after.push(step(&format!("Set {name} as login shell"), false, &["sudo", "chsh", "-s", path, user]));
    }
    after.push(step("Create Documents, Pictures and other home folders", false, &["xdg-user-dirs-update"]));

    packages.sort_unstable();
    packages.dedup();
    let mut install = vec!["sudo", "pacman", "-Syu", "--needed"];
    if yes {
        install.push("--noconfirm");
    }
    install.extend(&packages);
    install.extend(kernel_headers.iter().map(String::as_str));
    before.push(step("Update the system and install packages", true, &install));

    Plan { packages, kernel_headers, before, after, notes }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commands(plan: &Plan) -> String {
        plan.before.iter().chain(&plan.after).map(|s| s.argv.join(" ") + "\n").collect()
    }

    #[test]
    fn fresh_nvidia_laptop() {
        let sys = System {
            gpus: vec![Gpu::Intel, Gpu::NvidiaTuring],
            kernels: vec!["linux".into(), "linux-zen".into()],
            mkinitcpio: true,
            keyboard: "us".into(),
            ..Default::default()
        };
        let mut opts = Options::defaults(&sys);
        opts.set("gaming", "on").unwrap();
        let plan = build(&sys, &opts, "me", true);
        let all = commands(&plan);
        assert!(all.contains("linux-headers linux-zen-headers"));
        assert!(all.contains("mkinitcpio -P"));
        assert!(all.contains("multilib"));
        assert!(all.find("set-x11-keymap us").unwrap() < all.find("enable sddm.service").unwrap());
        assert!(plan.packages.contains(&"lib32-nvidia-utils"));
    }

    #[test]
    fn keeps_what_exists() {
        let sys = System {
            gpus: vec![Gpu::NvidiaTuring],
            installed: ["nvidia-utils", "tlp", "ufw"].map(String::from).into(),
            login_manager: Some("gdm".into()),
            other_network: Some("iwd".into()),
            ..Default::default()
        };
        let mut opts = Options::defaults(&sys);
        assert!(opts.set("nvidia", "on").is_err());
        assert!(opts.set("power", "on").is_err());
        let plan = build(&sys, &opts, "me", false);
        let all = commands(&plan);
        assert!(!all.contains("sddm") && !all.contains("networkmanager") && !all.contains("nvidia"));
        assert!(!all.contains("--noconfirm"));
        assert_eq!(plan.notes.len(), 2);
    }

    #[test]
    fn interrupted_run_can_be_repeated() {
        let sys = System {
            gpus: vec![Gpu::NvidiaTuring],
            installed: ["nvidia-utils", "nvidia-open-dkms", "ufw", "power-profiles-daemon"].map(String::from).into(),
            ..Default::default()
        };
        let mut opts = Options::defaults(&sys);
        for key in ["nvidia", "firewall", "power"] {
            opts.set(key, "on").unwrap();
        }
    }

    #[test]
    fn firewall_allows_ssh_before_enabling() {
        let sys = System { ssh_server: true, ..Default::default() };
        let mut opts = Options::defaults(&sys);
        opts.set("firewall", "on").unwrap();
        let all = commands(&build(&sys, &opts, "me", false));
        assert!(all.find("allow ssh").unwrap() < all.find("ENABLED=yes").unwrap());
    }
}
