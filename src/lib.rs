// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-webapp-manager — sandboxed web application (PWA) launcher registry.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebAppError {
    EmptyName,
    EmptyUrl,
    Duplicate(String),
    NotFound(String),
}

impl fmt::Display for WebAppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "app name must not be empty"),
            Self::EmptyUrl => write!(f, "app url must not be empty"),
            Self::Duplicate(n) => write!(f, "duplicate app: {n}"),
            Self::NotFound(n) => write!(f, "app not found: {n}"),
        }
    }
}

impl std::error::Error for WebAppError {}

/// A registered web application.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebApp {
    pub name: String,
    /// http(s) URL the app points at.
    pub url: String,
    /// Optional icon path or icon name.
    pub icon: Option<String>,
    /// Extra browser arguments for isolated launches.
    pub args: Vec<String>,
    /// Open in app mode (`--app=`) when supported.
    pub app_mode: bool,
}

impl WebApp {
    pub fn new(name: impl Into<String>, url: impl Into<String>) -> Result<Self, WebAppError> {
        let name = name.into();
        let url = url.into();
        if name.trim().is_empty() {
            return Err(WebAppError::EmptyName);
        }
        if url.trim().is_empty() {
            return Err(WebAppError::EmptyUrl);
        }
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return Err(WebAppError::EmptyUrl);
        }
        Ok(Self {
            name,
            url,
            icon: None,
            args: Vec::new(),
            app_mode: true,
        })
    }

    /// Browser argv prefix for launching this app isolated.
    pub fn launch_args(&self, browser: &str) -> Vec<String> {
        let mut v = vec![browser.to_string()];
        if self.app_mode {
            v.push(format!("--app={}", self.url));
        } else {
            v.push(self.url.clone());
        }
        v.extend(self.args.iter().cloned());
        v
    }
}

/// Registry of web applications.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct WebAppManager {
    apps: BTreeMap<String, WebApp>,
}

impl WebAppManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, app: WebApp) -> Result<(), WebAppError> {
        if self.apps.contains_key(&app.name) {
            return Err(WebAppError::Duplicate(app.name));
        }
        self.apps.insert(app.name.clone(), app);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Result<&WebApp, WebAppError> {
        self.apps
            .get(name)
            .ok_or_else(|| WebAppError::NotFound(name.to_string()))
    }

    pub fn get_mut(&mut self, name: &str) -> Result<&mut WebApp, WebAppError> {
        self.apps
            .get_mut(name)
            .ok_or_else(|| WebAppError::NotFound(name.to_string()))
    }

    pub fn remove(&mut self, name: &str) -> Result<WebApp, WebAppError> {
        self.apps
            .remove(name)
            .ok_or_else(|| WebAppError::NotFound(name.to_string()))
    }

    pub fn names(&self) -> Vec<&str> {
        self.apps.keys().map(String::as_str).collect()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_get_app_aaa() {
        let mut mgr = WebAppManager::new();
        mgr.add(WebApp::new("mail", "https://mail.example.com").unwrap())
            .unwrap();
        assert_eq!(mgr.get("mail").unwrap().url, "https://mail.example.com");
    }

    #[test]
    fn test_bad_url_rejected_aaa() {
        assert_eq!(
            WebApp::new("x", "file:///etc/passwd").unwrap_err(),
            WebAppError::EmptyUrl
        );
        assert_eq!(WebApp::new("x", "").unwrap_err(), WebAppError::EmptyUrl);
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut mgr = WebAppManager::new();
        let app = WebApp::new("mail", "https://mail.example.com").unwrap();
        mgr.add(app.clone()).unwrap();
        assert_eq!(
            mgr.add(app).unwrap_err(),
            WebAppError::Duplicate("mail".into())
        );
    }

    #[test]
    fn test_launch_args_app_mode_aaa() {
        let app = WebApp::new("docs", "https://docs.example.com").unwrap();
        let args = app.launch_args("firefox");
        assert_eq!(args[0], "firefox");
        assert_eq!(args[1], "--app=https://docs.example.com");
    }

    #[test]
    fn test_json_roundtrip_aaa() {
        let mut mgr = WebAppManager::new();
        mgr.add(WebApp::new("docs", "https://docs.example.com").unwrap())
            .unwrap();
        let back = WebAppManager::from_json(&mgr.to_json().unwrap()).unwrap();
        assert_eq!(back.names(), vec!["docs"]);
    }
}
