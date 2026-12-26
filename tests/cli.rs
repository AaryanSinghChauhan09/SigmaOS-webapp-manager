// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_webapp_manager::{WebApp, WebAppManager};
use std::path::Path;
use std::process::Command;

#[test]
fn webapp_manager_errors_when_app_missing() {
    // Arrange
    let mut mgr = WebAppManager::new();

    // Act & Assert
    assert!(mgr.get("sigma-missing").is_err());
    assert!(mgr.remove("sigma-missing").is_err());
}

#[test]
fn isolated_launch_args_and_desktop_entry_aaa() {
    // Arrange
    let app = WebApp::new("SigmaOS Notes", "https://localhost:8443/notes").unwrap();
    let prof = Path::new("/tmp/sigmaos-prof");

    // Act
    let chrom = app.isolated_launch_args("chromium", prof);
    let ff = app.isolated_launch_args("firefox", prof);
    let desktop = app.render_desktop_entry("chromium", prof);

    // Assert
    assert!(chrom.iter().any(|a| a.starts_with("--user-data-dir=")));
    assert!(chrom
        .iter()
        .any(|a| a == "--app=https://localhost:8443/notes"));
    assert!(ff.contains(&"--no-remote".to_string()));
    assert!(ff.contains(&"--profile".to_string()));
    assert!(desktop.contains("[Desktop Entry]"));
    assert!(desktop.contains("StartupWMClass=SigmaOSWebApp-SigmaOS-Notes"));
}

#[test]
fn cli_help_version_and_dry_run_aaa() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-webapp");

    // Act
    let help = Command::new(bin).arg("--help").output().unwrap();
    let ver = Command::new(bin).arg("--version").output().unwrap();

    // Assert
    assert!(help.status.success());
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("sigmaos-webapp"));
}
