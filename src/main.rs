mod detect;
mod files;
mod options;
mod plan;
mod theme;
mod ui;
mod wallpaper;

use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use options::{Options, Value};
use plan::{Plan, Step};

const HELP: &str = "hyprready by Botirocky
A complete Hyprland desktop for Arch-based systems

Usage: hyprready [options]

  (no options)       choose everything on one screen, review it, then install
  --set key=value    preset an option, can be repeated
  --yes              install without questions, using defaults and --set
  --dry-run          show what would happen and change nothing
  --configs-only     write the configuration files, install nothing
  --restore          bring back the files from before the last run
  --list             show every option for this computer
  -V, --version      show the version
  -h, --help         show this text

Example: hyprready --set theme=nord --set gaming=on --dry-run
";

#[derive(Default)]
struct Args {
    yes: bool,
    dry_run: bool,
    configs_only: bool,
    restore: bool,
    list: bool,
    set: Vec<(String, String)>,
}

fn parse(mut raw: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut args = Args::default();
    while let Some(arg) = raw.next() {
        match arg.as_str() {
            "--yes" => args.yes = true,
            "--dry-run" => args.dry_run = true,
            "--configs-only" => args.configs_only = true,
            "--restore" => args.restore = true,
            "--list" => args.list = true,
            "--set" => {
                let pair = raw.next().ok_or("--set needs key=value")?;
                let (k, v) = pair.split_once('=').ok_or("--set needs key=value")?;
                args.set.push((k.into(), v.into()));
            }
            _ => return Err(format!("unknown option '{arg}', see --help")),
        }
    }
    Ok(args)
}

fn quote(arg: &str) -> String {
    let plain = !arg.is_empty() && arg.chars().all(|c| c.is_ascii_alphanumeric() || "-_./:=+@".contains(c));
    if plain { arg.into() } else { format!("'{}'", arg.replace('\'', r"'\''")) }
}

fn command_line(step: &Step) -> String {
    step.argv.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" ")
}

fn summary(plan: &Plan, replaced: &[&str], configs_only: bool) -> ui::Summary {
    let mut lines = Vec::new();
    let mut section = |title: String, body: Vec<String>| {
        if !body.is_empty() {
            lines.push((title, true));
            lines.extend(body.into_iter().map(|l| (format!("  {l}"), false)));
            lines.push((String::new(), false));
        }
    };
    section("Good to know".into(), plan.notes.clone());
    if !configs_only {
        let mut packages: Vec<&str> = plan.packages.clone();
        packages.extend(plan.kernel_headers.iter().map(String::as_str));
        section(format!("{} packages from the official repositories", packages.len()), vec![packages.join(" ")]);
        let steps = plan.before.iter().chain(&plan.after).map(|s| s.title.clone()).collect();
        section("System steps".into(), steps);
    }
    section(
        "Your files that will be replaced (a backup is made first)".into(),
        replaced.iter().map(|p| format!("~/{p}")).collect(),
    );
    ui::Summary { lines }
}

fn run_step(step: &Step, number: usize, total: usize) -> Result<(), String> {
    println!("\n\x1b[1;35m[{number}/{total}]\x1b[0m \x1b[1m{}\x1b[0m", step.title);
    let status = Command::new(&step.argv[0]).args(&step.argv[1..]).status();
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("{} failed ({s})\n  {}", step.title, command_line(step))),
        Err(e) => Err(format!("{} could not start: {e}\n  {}", step.title, command_line(step))),
    }
}

fn verify(home: &Path) -> Result<(), String> {
    let out = Command::new("Hyprland")
        .arg("--verify-config")
        .arg("-c")
        .arg(home.join(".config/hypr/hyprland.lua"))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Hyprland could not start: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Err(match text.split_once("Config parsing result:") {
        Some((_, result)) => format!("Hyprland reports a problem in its config: {}", result.trim()),
        None => "The new Hyprland config could not be checked here. Check it after logging in with: hyprctl configerrors".into(),
    })
}

fn app() -> Result<(), String> {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.iter().any(|a| a == "-h" || a == "--help") {
        print!("{HELP}");
        return Ok(());
    }
    if raw.iter().any(|a| a == "-V" || a == "--version") {
        println!("hyprready {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let args = parse(raw.into_iter())?;
    let home = std::env::var_os("HOME").map(PathBuf::from).filter(|h| h.is_absolute()).ok_or("HOME is not set")?;
    let id = |flag| {
        Command::new("id").arg(flag).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    if id("-u").map_err(|e| e.to_string())? == "0" {
        return Err("run hyprready as your normal user; it asks for sudo when needed".into());
    }

    if args.restore {
        let backup = files::latest_backup(&home).ok_or("there is no backup to restore")?;
        let count = files::restore(&home, &backup).map_err(|e| format!("restore stopped: {e}"))?;
        println!("Restored {count} files. The replaced versions are kept in {}", backup.join("after").display());
        println!("Installed packages and services stay.");
        return Ok(());
    }
    if !Path::new("/usr/bin/pacman").exists() {
        return Err("pacman was not found; hyprready supports Arch Linux and systems based on it".into());
    }

    let sys = detect::system();
    let mut opts = Options::defaults(&sys);
    for (key, value) in &args.set {
        opts.set(key, value)?;
    }
    if args.list {
        for item in &opts.0 {
            let values = match &item.value {
                Value::Toggle(_) => "on, off".into(),
                Value::Pick(list, _) => list.join(", "),
                Value::Text(_) => "layout code".into(),
            };
            println!("{:<11} {:<28} {}", item.key, values, item.help);
        }
        return Ok(());
    }

    let user = id("-un").map_err(|e| e.to_string())?;
    let summarize = |opts: &Options| {
        let rendered = files::render(&sys, opts);
        let plan = plan::build(&sys, opts, &user, args.yes);
        summary(&plan, &files::replaced(&home, &rendered), args.configs_only)
    };
    if args.yes || args.dry_run {
        for (line, _) in summarize(&opts).lines {
            println!("{line}");
        }
    } else {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err("no terminal for the options screen; use --yes or --dry-run".into());
        }
        if !ui::choose(&sys, &mut opts, summarize).map_err(|e| e.to_string())? {
            println!("Nothing was changed.");
            return Ok(());
        }
    }

    let plan = plan::build(&sys, &opts, &user, args.yes);
    if args.dry_run {
        if !args.configs_only {
            println!("Commands");
            for step in plan.before.iter().chain(&plan.after) {
                println!("  {}", command_line(step));
            }
        }
        println!("\nDry run: nothing was changed.");
        return Ok(());
    }

    let mut problems = Vec::new();
    let total = if args.configs_only { 1 } else { plan.before.len() + plan.after.len() + 1 };
    let mut number = 0;
    if !args.configs_only {
        for step in plan.before.iter().chain(&plan.after) {
            number += 1;
            if let Err(e) = run_step(step, number, total) {
                if step.required {
                    return Err(format!("{e}\n\nStopped here. Your configuration files were not touched. Fix the problem and run hyprready again; finished steps are safe to repeat."));
                }
                eprintln!("\x1b[33mwarning:\x1b[0m {e}");
                problems.push(e);
            }
        }
    }
    println!("\n\x1b[1;35m[{total}/{total}]\x1b[0m \x1b[1mWrite the desktop configuration\x1b[0m");
    let backup = files::install(&home, &files::render(&sys, &opts))
        .map_err(|e| format!("writing the configuration stopped: {e}\nRun hyprready --restore to undo it."))?;
    if let Some(path) = backup {
        println!("Backup: {}", path.display());
    }
    if Path::new("/usr/bin/Hyprland").exists()
        && let Err(e) = verify(&home)
    {
        problems.push(e);
    }

    println!("\n\x1b[1;35m{}\n{}\x1b[0m  by Botirocky\n", ui::LOGO[0], ui::LOGO[1]);
    if !problems.is_empty() {
        println!("Finished, but these need attention:");
        for problem in &problems {
            println!("  {problem}");
        }
        println!();
    }
    for note in &plan.notes {
        println!("{note}");
    }
    println!("Reboot, then choose Hyprland on the login screen.");
    println!("Super+/ shows every shortcut. Super+Return opens a terminal, Super+Space the app launcher.");
    println!("Put your own settings in ~/.config/hypr/user.lua; hyprready never overwrites it.");
    println!("Undo the configuration with: hyprready --restore");
    Ok(())
}

fn main() -> ExitCode {
    match app() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("\x1b[31merror:\x1b[0m {e}");
            ExitCode::FAILURE
        }
    }
}
