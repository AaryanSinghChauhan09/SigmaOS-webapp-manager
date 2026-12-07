//! sigmaos-webapp — SigmaOS web application launcher CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_webapp_manager`. Persists to
//! `$XDG_STATE_HOME/sigmaos/webapps.json`.

use sigmaos_webapp_manager::{WebApp, WebAppManager};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{exit, Command};

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/webapps.json")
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
        "firefox",
        "chromium",
        "google-chrome",
        "brave-browser",
        "zen-browser",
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

fn usage() -> ! {
    eprintln!("usage: sigmaos-webapp <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <name> <https-url> [--icon <path>] [--no-app-mode]");
    eprintln!("  remove <name>");
    eprintln!("  list");
    eprintln!("  get <name>");
    eprintln!("  launch <name> [--browser <binary>]");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 3 {
                    return Err("usage: sigmaos-webapp add <name> <https-url> [--icon <path>] [--no-app-mode]".into());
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
                        other => return Err(format!("unknown flag: {other}")),
                    }
                }
                let mut m = load();
                m.add(app).map_err(|e| e.to_string())?;
                save(&m)?;
                println!("app '{}' added", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-webapp remove <name>".into());
                }
                let mut m = load();
                m.remove(&args[1]).map_err(|e| e.to_string())?;
                save(&m)?;
                println!("app '{}' removed", args[1]);
            }
            "list" => {
                let m = load();
                for n in m.names() {
                    let a = m.get(n).map_err(|e| e.to_string())?;
                    println!("{} -> {}", n, a.url);
                }
                if m.names().is_empty() {
                    println!("(no apps)");
                }
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-webapp get <name>".into());
                }
                let a = load().get(&args[1]).map_err(|e| e.to_string())?.clone();
                println!("name: {}", a.name);
                println!("url: {}", a.url);
                println!("icon: {}", a.icon.as_deref().unwrap_or("(none)"));
                println!("app_mode: {}", a.app_mode);
                println!("args: {}", a.args.join(" "));
            }
            "launch" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-webapp launch <name> [--browser <binary>]".into());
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
                let browser = browser.or_else(find_browser).ok_or_else(|| {
                    "no supported browser found (firefox/chromium/brave/zen)".to_string()
                })?;
                let m = load();
                let app = m.get(&args[1]).map_err(|e| e.to_string())?.clone();
                let argv = app.launch_args(&browser);
                let status = Command::new(&argv[0])
                    .args(&argv[1..])
                    .status()
                    .map_err(|e| format!("failed to launch {browser}: {e}"))?;
                exit(status.code().unwrap_or(1));
            }
            "path" => println!("{}", state_path().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-webapp: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
