use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::detect::{Gpu, System};
use crate::options::Options;
use crate::{theme, wallpaper};

pub struct Rendered {
    pub path: &'static str,
    pub data: Vec<u8>,
    pub executable: bool,
    pub keep_existing: bool,
}

const STATE: &str = ".local/state/hyprready/backups";

pub fn render(sys: &System, opts: &Options) -> Vec<Rendered> {
    let theme = theme::find(opts.text("theme"));
    let keyboard = opts.text("keyboard");
    let mut autostart = String::from("    hl.exec_cmd(\"hypridle\")\n");
    if sys.other_network.is_none() {
        autostart += "    hl.exec_cmd(\"nm-applet --indicator\")\n";
    }
    if opts.on("bluetooth") {
        autostart += "    hl.exec_cmd(\"blueman-applet\")\n";
    }
    let browser = opts.text("browser");
    let browser_bind = if browser == "none" {
        String::new()
    } else {
        format!("run(\"SUPER + B\", \"{browser}\", \"Open browser\")\n")
    };
    let only_nvidia = sys.gpus == [Gpu::NvidiaTuring] && (opts.on("nvidia") || sys.has_nvidia_driver());
    let nvidia_env = if only_nvidia {
        "hl.env(\"LIBVA_DRIVER_NAME\", \"nvidia\")\nhl.env(\"__GLX_VENDOR_LIBRARY_NAME\", \"nvidia\")\n"
    } else {
        ""
    };
    let values = [
        ("terminal", opts.text("terminal")),
        ("files", opts.text("files")),
        ("keyboard", keyboard),
        ("kb_options", if keyboard.contains(',') { "grp:alt_shift_toggle" } else { "" }),
        ("autostart", &autostart),
        ("browser_bind", &browser_bind),
        ("nvidia_env", nvidia_env),
        ("idle", if opts.on("autolock") { include_str!("../assets/hypridle-lock.conf") } else { "" }),
        ("network_click", if sys.other_network.is_none() { ",\n        \"on-click\": \"nm-connection-editor\"" } else { "" }),
    ];
    let fill = |template: &str| {
        let mut text = template.to_string();
        for (key, value) in values.iter().chain(&theme.colors) {
            text = text.replace(&format!("@{key}@"), value);
        }
        text.into_bytes()
    };
    let file = |path, template| Rendered {
        path,
        data: fill(template),
        executable: path.ends_with(".sh"),
        keep_existing: false,
    };
    let gtk = include_str!("../assets/gtk.ini");
    vec![
        file(".config/hypr/hyprland.lua", include_str!("../assets/hyprland.lua")),
        file(".config/hypr/hypridle.conf", include_str!("../assets/hypridle.conf")),
        file(".config/hypr/hyprlock.conf", include_str!("../assets/hyprlock.conf")),
        file(".config/hypr/hyprpaper.conf", include_str!("../assets/hyprpaper.conf")),
        file(".config/hypr/hyprready/keys.sh", include_str!("../assets/keys.sh")),
        file(".config/hypr/hyprready/power.sh", include_str!("../assets/power.sh")),
        file(".config/waybar/config", include_str!("../assets/waybar.json")),
        file(".config/waybar/style.css", include_str!("../assets/waybar.css")),
        file(".config/rofi/config.rasi", include_str!("../assets/rofi.rasi")),
        file(".config/mako/config", include_str!("../assets/mako.conf")),
        file(".config/gtk-3.0/settings.ini", gtk),
        file(".config/gtk-4.0/settings.ini", gtk),
        if opts.text("terminal") == "foot" {
            file(".config/foot/foot.ini", include_str!("../assets/foot.ini"))
        } else {
            file(".config/kitty/kitty.conf", include_str!("../assets/kitty.conf"))
        },
        Rendered {
            path: ".local/share/hyprready/wallpaper.png",
            data: wallpaper::png(theme, 2560, 1440),
            executable: false,
            keep_existing: false,
        },
        Rendered {
            path: ".config/hypr/user.lua",
            data: Vec::new(),
            executable: false,
            keep_existing: true,
        },
    ]
}

fn exists(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

pub fn replaced<'a>(home: &Path, files: &'a [Rendered]) -> Vec<&'a str> {
    files
        .iter()
        .filter(|f| {
            let path = home.join(f.path);
            exists(&path) && !f.keep_existing && fs::read(&path).ok().as_ref() != Some(&f.data)
        })
        .map(|f| f.path)
        .collect()
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to.parent().expect("file has a parent"))?;
    if from.symlink_metadata()?.is_symlink() {
        symlink(fs::read_link(from)?, to)
    } else {
        fs::copy(from, to).map(|_| ())
    }
}

fn write(path: &Path, data: &[u8], executable: bool) -> io::Result<()> {
    fs::create_dir_all(path.parent().expect("file has a parent"))?;
    let mut name = path.file_name().expect("file has a name").to_os_string();
    name.push(".hyprready-new");
    let temp = path.with_file_name(name);
    fs::write(&temp, data)?;
    fs::set_permissions(&temp, fs::Permissions::from_mode(if executable { 0o755 } else { 0o644 }))?;
    fs::rename(&temp, path)
}

pub fn install(home: &Path, files: &[Rendered]) -> io::Result<Option<PathBuf>> {
    let pending: Vec<_> = files
        .iter()
        .filter(|f| {
            let path = home.join(f.path);
            !exists(&path) || (!f.keep_existing && fs::read(&path).ok().as_ref() != Some(&f.data))
        })
        .collect();
    if pending.is_empty() {
        return Ok(None);
    }
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let backup = home.join(STATE).join(format!("{stamp:015}"));
    fs::create_dir_all(&backup)?;
    let mut manifest = fs::File::create(backup.join("manifest"))?;
    for file in pending {
        let path = home.join(file.path);
        if exists(&path) {
            copy(&path, &backup.join("before").join(file.path))?;
            writeln!(manifest, "replaced\t{}", file.path)?;
        } else {
            writeln!(manifest, "created\t{}", file.path)?;
        }
        manifest.sync_all()?;
        write(&path, &file.data, file.executable)?;
    }
    Ok(Some(backup))
}

pub fn latest_backup(home: &Path) -> Option<PathBuf> {
    let mut all: Vec<_> = fs::read_dir(home.join(STATE))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("manifest").exists())
        .collect();
    all.sort();
    all.pop()
}

pub fn restore(home: &Path, backup: &Path) -> io::Result<usize> {
    let manifest = fs::read_to_string(backup.join("manifest"))?;
    let mut count = 0;
    for (kind, relative) in manifest.lines().filter_map(|l| l.split_once('\t')) {
        let path = home.join(relative);
        let kept = backup.join("after").join(relative);
        if exists(&path) {
            if exists(&kept) {
                fs::remove_file(&kept)?;
            }
            copy(&path, &kept)?;
        }
        if kind == "replaced" {
            let mut name = path.file_name().expect("file has a name").to_os_string();
            name.push(".hyprready-new");
            let temp = path.with_file_name(name);
            copy(&backup.join("before").join(relative), &temp)?;
            fs::rename(&temp, &path)?;
        } else if exists(&path) {
            fs::remove_file(&path)?;
        }
        count += 1;
    }
    fs::rename(backup.join("manifest"), backup.join("manifest.restored"))?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hyprready-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn every_placeholder_is_filled() {
        let sys = System { gpus: vec![Gpu::NvidiaTuring], keyboard: "us,hu".into(), ..Default::default() };
        for name in theme::NAMES {
            for terminal in ["kitty", "foot"] {
                let mut opts = Options::defaults(&sys);
                opts.set("theme", name).unwrap();
                opts.set("terminal", terminal).unwrap();
                for file in render(&sys, &opts) {
                    let Ok(text) = String::from_utf8(file.data) else { continue };
                    for word in text.split('@').skip(1).step_by(2) {
                        let token = !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c == '_' || c == '2');
                        assert!(!token, "{} still has @{word}@", file.path);
                    }
                }
            }
        }
    }

    #[test]
    fn install_and_restore_round_trip() {
        let home = home("round");
        let hypr = home.join(".config/hypr");
        fs::create_dir_all(&hypr).unwrap();
        fs::write(hypr.join("hyprland.lua"), "mine").unwrap();
        fs::write(hypr.join("user.lua"), "custom").unwrap();
        fs::write(home.join("dotfile"), "linked").unwrap();
        symlink(home.join("dotfile"), hypr.join("hyprlock.conf")).unwrap();
        let sys = System { keyboard: "us".into(), ..Default::default() };
        let files = render(&sys, &Options::defaults(&sys));

        let backup = install(&home, &files).unwrap().unwrap();
        assert_ne!(fs::read_to_string(hypr.join("hyprland.lua")).unwrap(), "mine");
        assert_eq!(fs::read_to_string(hypr.join("user.lua")).unwrap(), "custom");
        assert_eq!(fs::read_to_string(home.join("dotfile")).unwrap(), "linked");
        assert!(install(&home, &files).unwrap().is_none());
        assert_eq!(latest_backup(&home).unwrap(), backup);

        restore(&home, &backup).unwrap();
        assert_eq!(fs::read_to_string(hypr.join("hyprland.lua")).unwrap(), "mine");
        assert_eq!(fs::read_link(hypr.join("hyprlock.conf")).unwrap(), home.join("dotfile"));
        assert!(!home.join(".config/waybar/config").exists());
        assert!(latest_backup(&home).is_none());
        fs::remove_dir_all(home).unwrap();
    }
}
