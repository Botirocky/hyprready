use crate::detect::{Gpu, System, valid_layout};
use crate::theme;

pub enum Value {
    Toggle(bool),
    Pick(&'static [&'static str], usize),
    Text(String),
}

pub struct Item {
    pub key: &'static str,
    pub group: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub value: Value,
}

pub struct Options(pub Vec<Item>);

impl Options {
    pub fn defaults(sys: &System) -> Self {
        let mut items = Vec::new();
        let mut add = |group, key, label, value, help| {
            items.push(Item { key, group, label, help, value })
        };
        let on = Value::Toggle;
        add("Look", "theme", "Theme", Value::Pick(&theme::NAMES, 0),
            "Colors for the bar, launcher, notifications, lock screen, terminal and a matching generated wallpaper.");
        add("Look", "keyboard", "Keyboard layout", Value::Text(sys.keyboard.clone()),
            "XKB layout code such as us, gb, de or hu. Separate several with commas; Alt+Shift switches between them.");
        add("Apps", "terminal", "Terminal", Value::Pick(&["kitty", "foot"], 0),
            "kitty is GPU-accelerated and shows images. foot is smaller and starts faster.");
        add("Apps", "files", "File manager", Value::Pick(&["thunar", "nautilus", "dolphin"], 0),
            "Includes trash, network folders and USB drives.");
        add("Apps", "browser", "Browser", Value::Pick(&["firefox", "chromium", "none"], 0),
            "Opens with Super+B. Choose none to keep what you already use.");
        add("Apps", "shell", "Login shell", Value::Pick(&["keep", "fish", "zsh"], 0),
            "keep leaves your current shell alone. The others are installed and set as your login shell.");
        add("Apps", "media", "Media viewers", on(true),
            "mpv for video, imv for images and zathura for PDF files.");
        add("Extras", "gaming", "Gaming", on(false),
            "Steam, GameMode, MangoHud, Gamescope and 32-bit graphics drivers. Turns on the multilib repository.");
        add("Extras", "dev", "Developer tools", on(false),
            "git, base-devel, neovim, GitHub CLI, ripgrep, fd, fzf and btop.");
        add("Extras", "flatpak", "Flatpak", on(false),
            "Flatpak with the Flathub app store.");
        add("Extras", "cjk", "Asian fonts", on(false),
            "Chinese, Japanese and Korean fonts. About 300 MB on disk.");
        add("System", "autolock", "Automatic lock", on(true),
            "Locks after 10 minutes, turns the screen off after 15. Never suspends by itself.");
        if sys.gpus.contains(&Gpu::NvidiaTuring) && !sys.has_nvidia_driver() {
            add("System", "nvidia", "NVIDIA driver", on(true),
                "Open kernel modules built for each installed kernel. Needs a reboot.");
        }
        add("System", "bluetooth", "Bluetooth", on(sys.bluetooth),
            "Bluetooth service and a tray app for pairing devices.");
        add("System", "printing", "Printing", on(false),
            "CUPS and a printer setup window.");
        if !sys.has_power_manager() {
            add("System", "power", "Power profiles", on(sys.battery),
                "Switch between power saver, balanced and performance.");
        }
        if !sys.installed.contains("firewalld") && !sys.firewall_on {
            add("System", "firewall", "Firewall", on(false),
                "Blocks incoming connections with ufw. SSH stays open if the SSH server is enabled.");
        }
        Options(items)
    }

    pub fn on(&self, key: &str) -> bool {
        self.0
            .iter()
            .any(|i| i.key == key && matches!(i.value, Value::Toggle(true)))
    }

    pub fn text(&self, key: &str) -> &str {
        match self.0.iter().find(|i| i.key == key).map(|i| &i.value) {
            Some(Value::Pick(list, i)) => list[*i],
            Some(Value::Text(t)) => t,
            _ => "",
        }
    }

    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        let item = self
            .0
            .iter_mut()
            .find(|i| i.key == key)
            .ok_or_else(|| format!("option '{key}' does not exist or does not apply to this computer"))?;
        match &mut item.value {
            Value::Toggle(b) => {
                *b = match value {
                    "on" => true,
                    "off" => false,
                    _ => return Err(format!("{key} takes on or off")),
                }
            }
            Value::Pick(list, i) => {
                *i = list
                    .iter()
                    .position(|v| *v == value)
                    .ok_or_else(|| format!("{key} takes one of: {}", list.join(", ")))?
            }
            Value::Text(t) => {
                if !valid_layout(value) {
                    return Err(format!("'{value}' is not a valid keyboard layout"));
                }
                *t = value.to_string();
            }
        }
        Ok(())
    }
}

impl System {
    pub fn has_nvidia_driver(&self) -> bool {
        let unfinished = self.installed.contains("nvidia-open-dkms") && !self.nvidia_loaded;
        let utils = |p: &String| p.starts_with("nvidia-") && p.ends_with("utils");
        !unfinished && self.installed.iter().any(utils)
    }

    pub fn has_power_manager(&self) -> bool {
        self.power_profiles_on
            || ["tlp", "tuned", "tuned-ppd", "auto-cpufreq"]
                .iter()
                .any(|p| self.installed.contains(*p))
    }
}
