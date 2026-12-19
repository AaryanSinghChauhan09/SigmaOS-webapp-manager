// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_webapp_manager::WebAppManager;

#[test]
fn webapp_manager_errors_when_app_missing() {
    // Arrange
    let mut mgr = WebAppManager::new();

    // Act & Assert
    assert!(mgr.get("sigma-missing").is_err());
    assert!(mgr.remove("sigma-missing").is_err());
}
