use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Default, Clone)]
pub struct System {
    pub distro: String,
    pub gpus: Vec<Gpu>,
    pub battery: bool,
    pub bluetooth: bool,
    pub login_manager: Option<String>,
    pub other_network: Option<String>,
    pub installed: HashSet<String>,
    pub kernels: Vec<String>,
    pub keyboard: String,
    pub multilib: bool,
    pub ssh_server: bool,
    pub mkinitcpio: bool,
    pub nvidia_loaded: bool,
    pub firewall_on: bool,
    pub power_profiles_on: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gpu {
    Amd,
    Intel,
    NvidiaTuring,
    NvidiaOld,
    Other,
}

impl Gpu {
    pub fn label(self) -> &'static str {
        match self {
            Gpu::Amd => "AMD",
            Gpu::Intel => "Intel",
            Gpu::NvidiaTuring => "NVIDIA (GTX 16 / RTX or newer)",
            Gpu::NvidiaOld => "NVIDIA (older than GTX 16)",
            Gpu::Other => "Other / virtual",
        }
    }
}

pub fn classify(vendor: &str, device: &str) -> Gpu {
    let id = u32::from_str_radix(device.trim().trim_start_matches("0x"), 16).unwrap_or(0);
    match vendor.trim() {
        "0x1002" => Gpu::Amd,
        "0x8086" => Gpu::Intel,
        "0x10de" if id >= 0x1e00 => Gpu::NvidiaTuring,
        "0x10de" => Gpu::NvidiaOld,
        _ => Gpu::Other,
    }
}

fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn output(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn enabled(unit: &str) -> bool {
    output("systemctl", &["is-enabled", unit]).trim() == "enabled"
}

fn entries(dir: &str) -> Vec<std::path::PathBuf> {
    fs::read_dir(dir)
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default()
}

fn gpus() -> Vec<Gpu> {
    let mut found = Vec::new();
    for dev in entries("/sys/bus/pci/devices") {
        if read(dev.join("class")).starts_with("0x03") {
            let gpu = classify(&read(dev.join("vendor")), &read(dev.join("device")));
            if !found.contains(&gpu) {
                found.push(gpu);
            }
        }
    }
    found
}

pub fn valid_layout(layout: &str) -> bool {
    !layout.is_empty()
        && layout
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ",_-".contains(c))
}

pub fn keyboard_from(localectl: &str, vconsole: &str) -> String {
    let x11 = localectl
        .lines()
        .find_map(|l| l.trim().strip_prefix("X11 Layout:"))
        .map(str::trim)
        .filter(|l| valid_layout(l) && *l != "(unset)");
    if let Some(layout) = x11 {
        return layout.to_string();
    }
    let console = vconsole
        .lines()
        .find_map(|l| l.trim().strip_prefix("KEYMAP="))
        .unwrap_or("us")
        .trim_matches('"');
    let short: String = console
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    match short.as_str() {
        "uk" => "gb".into(),
        s if s.len() == 2 => s.into(),
        _ => "us".into(),
    }
}

pub fn system() -> System {
    let os = read("/etc/os-release");
    let distro = os
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .unwrap_or("Unknown")
        .trim_matches('"')
        .to_string();
    let login_manager = fs::read_link("/etc/systemd/system/display-manager.service")
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()));
    let other_network = ["systemd-networkd", "iwd", "dhcpcd", "connman"]
        .into_iter()
        .find(|u| enabled(&format!("{u}.service")))
        .filter(|_| !enabled("NetworkManager.service"))
        .map(String::from);
    System {
        distro,
        gpus: gpus(),
        battery: entries("/sys/class/power_supply").iter().any(|p| {
            read(p.join("type")).trim() == "Battery" && read(p.join("scope")).trim() != "Device"
        }),
        bluetooth: !entries("/sys/class/bluetooth").is_empty(),
        login_manager,
        other_network,
        installed: output("pacman", &["-Qq"]).lines().map(String::from).collect(),
        kernels: entries("/usr/lib/modules")
            .iter()
            .map(|p| read(p.join("pkgbase")).trim().to_string())
            .filter(|k| !k.is_empty())
            .collect(),
        keyboard: keyboard_from(&output("localectl", &["status"]), &read("/etc/vconsole.conf")),
        multilib: read("/etc/pacman.conf").lines().any(|l| l.trim() == "[multilib]"),
        ssh_server: enabled("sshd.service"),
        mkinitcpio: Path::new("/usr/bin/mkinitcpio").exists(),
        nvidia_loaded: Path::new("/sys/module/nvidia").exists(),
        firewall_on: read("/etc/ufw/ufw.conf").lines().any(|l| l.trim() == "ENABLED=yes") && enabled("ufw.service"),
        power_profiles_on: enabled("power-profiles-daemon.service"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nvidia_generations() {
        assert_eq!(classify("0x10de\n", "0x1b80\n"), Gpu::NvidiaOld);
        assert_eq!(classify("0x10de", "0x2182"), Gpu::NvidiaTuring);
        assert_eq!(classify("0x1002", "0x73bf"), Gpu::Amd);
        assert_eq!(classify("0x1af4", "0x1050"), Gpu::Other);
    }

    #[test]
    fn keyboard_sources() {
        assert_eq!(keyboard_from("  X11 Layout: hu\n", "KEYMAP=us"), "hu");
        assert_eq!(keyboard_from("X11 Layout: (unset)", "KEYMAP=de-latin1"), "de");
        assert_eq!(keyboard_from("", "KEYMAP=uk"), "gb");
        assert_eq!(keyboard_from("", ""), "us");
        assert!(!valid_layout("us\"); os.execute(\""));
    }
}
