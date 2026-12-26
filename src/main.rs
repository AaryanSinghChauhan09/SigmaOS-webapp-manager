//! sigmaos-webapp — SigmaOS web application launcher CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_webapp_manager`. Persists to
//! `$XDG_STATE_HOME/sigmaos/webapps.json`.

use sigmaos_webapp_manager::{WebApp, WebAppManager};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{exit, Command};

fn state_dir() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos")
}

fn state_path() -> PathBuf {
    state_dir().join("webapps.json")
}

fn profile_dir(name: &str) -> PathBuf {
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    state_dir().join("webapp-profiles").join(safe)
}

fn load() -> WebAppManager {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(m) = WebAppManager::from_json(&text) {
                return m;
            }
        }
    }
    WebAppManager::new()
}

fn save(m: &WebAppManager) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    fs::write(&path, m.to_json().map_err(|e| e.to_string())?)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn find_browser() -> Option<String> {
    for b in [
        "chromium",
        "brave-browser",
        "firefox",
        "librewolf",
        "waterfox",
        "zen-browser",
        "google-chrome",
    ] {
        if Command::new("which")
            .arg(b)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(b.to_string());
        }
    }
    None
}

const USAGE: &str = "usage: sigmaos-webapp <command> [args]\n\
commands:\n\
  add <name> <https-url> [--icon <path>] [--no-app-mode] [--dry-run]\n\
  remove <name> [--dry-run]\n\
  list [--json]\n\
  get <name> [--json]\n\
  desktop <name> [--browser <binary>]\n\
  launch <name> [--browser <binary>] [--dry-run] [--json]\n\
  path\n\
  --version, -V | --help, -h";

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return;
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("sigmaos-webapp {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    let json = args.iter().any(|a| a == "--json");
    let dry_run = args.iter().any(|a| a == "--dry-run");

    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 3 {
                    return Err(
                        "usage: sigmaos-webapp add <name> <https-url> [--icon <path>] [--no-app-mode] [--dry-run]"
                            .into(),
                    );
                }
                let mut app = WebApp::new(&args[1], &args[2]).map_err(|e| e.to_string())?;
                let mut i = 3;
                while i < args.len() {
                    match args[i].as_str() {
                        "--icon" if i + 1 < args.len() => {
                            app.icon = Some(args[i + 1].clone());
                            i += 2;
                        }
                        "--no-app-mode" => {
                            app.app_mode = false;
                            i += 1;
                        }
                        "--dry-run" | "--json" => i += 1,
                        other => return Err(format!("unknown flag: {other}")),
                    }
                }
                let mut m = load();
                m.add(app).map_err(|e| e.to_string())?;
                if !dry_run {
                    save(&m)?;
                }
                if json {
                    println!(
                        "{{\"action\":\"add\",\"name\":\"{}\",\"dry_run\":{}}}",
                        args[1], dry_run
                    );
                } else if dry_run {
                    println!("dry-run: app '{}' validated", args[1]);
                } else {
                    println!("app '{}' added", args[1]);
                }
            }
            "remove" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-webapp remove <name>".into());
                }
                let mut m = load();
                m.remove(&args[1]).map_err(|e| e.to_string())?;
                if !dry_run {
                    save(&m)?;
                }
                println!("app '{}' removed", args[1]);
            }
            "list" => {
                let m = load();
                if json {
                    println!("{}", m.to_json().map_err(|e| e.to_string())?);
                } else {
                    for n in m.names() {
                        let a = m.get(n).map_err(|e| e.to_string())?;
                        println!("{} -> {}", n, a.url);
                    }
                    if m.names().is_empty() {
                        println!("(no apps)");
                    }
                }
            }
            "get" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-webapp get <name>".into());
                }
                let a = load().get(&args[1]).map_err(|e| e.to_string())?.clone();
                if json {
                    println!(
                        "{{\"name\":\"{}\",\"url\":\"{}\",\"app_mode\":{}}}",
                        a.name, a.url, a.app_mode
                    );
                } else {
                    println!("name: {}", a.name);
                    println!("url: {}", a.url);
                    println!("icon: {}", a.icon.as_deref().unwrap_or("(none)"));
                    println!("app_mode: {}", a.app_mode);
                    println!("args: {}", a.args.join(" "));
                }
            }
            "desktop" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-webapp desktop <name> [--browser <binary>]".into());
                }
                let mut browser: Option<String> = None;
                let mut i = 2;
                while i < args.len() {
                    if args[i] == "--browser" && i + 1 < args.len() {
                        browser = Some(args[i + 1].clone());
                        i += 2;
                    } else {
                        return Err(format!("unknown flag: {}", args[i]));
                    }
                }
                let browser = browser.unwrap_or_else(|| "chromium".to_string());
                let m = load();
                let app = m.get(&args[1]).map_err(|e| e.to_string())?.clone();
                print!(
                    "{}",
                    app.render_desktop_entry(&browser, &profile_dir(&app.name))
                );
            }
            "launch" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-webapp launch <name> [--browser <binary>] [--dry-run] [--json]".into());
                }
                let mut browser: Option<String> = None;
                let mut i = 2;
                while i < args.len() {
                    match args[i].as_str() {
                        "--browser" if i + 1 < args.len() => {
                            browser = Some(args[i + 1].clone());
                            i += 2;
                        }
                        "--dry-run" | "--json" => i += 1,
                        other => return Err(format!("unknown flag: {other}")),
                    }
                }
                let m = load();
                let app = m.get(&args[1]).map_err(|e| e.to_string())?.clone();
                let pdir = profile_dir(&app.name);
                let browser = if dry_run {
                    browser
                        .or_else(find_browser)
                        .unwrap_or_else(|| "chromium".to_string())
                } else {
                    browser.or_else(find_browser).ok_or_else(|| {
                        "no supported browser found (chromium/brave/firefox/librewolf/waterfox/zen)"
                            .to_string()
                    })?
                };
                let argv = app.isolated_launch_args(&browser, &pdir);
                if dry_run {
                    if json {
                        println!(
                            "{{\"dry_run\":true,\"browser\":\"{}\",\"profile\":\"{}\"}}",
                            browser,
                            pdir.display()
                        );
                    } else {
                        println!("dry-run: {}", argv.join(" "));
                    }
                    return Ok(());
                }
                fs::create_dir_all(&pdir)
                    .map_err(|e| format!("cannot create profile {}: {e}", pdir.display()))?;
                let status = Command::new(&argv[0])
                    .args(&argv[1..])
                    .status()
                    .map_err(|e| format!("failed to launch {}: {e}", argv[0]))?;
                if !status.success() {
                    return Err(format!("{} exited with {status}", argv[0]));
                }
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => {
                return Err(format!("unknown command '{other}'"));
            }
        }
        Ok(())
    })();

    if let Err(e) = result {
        eprintln!("sigmaos-webapp: {e}");
        exit(1);
    }
}
