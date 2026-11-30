use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const DEFAULT_SERVER_URL: &str = "https://s.atlasmsg.app";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedConfig {
    #[serde(default)]
    server_url_override: Option<String>,
    #[serde(default)]
    auth_token: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    server_url_override: Option<String>,
    auth_token: Option<String>,
    persist: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            server_url_override: None,
            auth_token: None,
            persist: false,
        }
    }
}

impl ServerConfig {
    pub fn load() -> Self {
        let persisted = config_path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<PersistedConfig>(&raw).ok())
            .unwrap_or_default();
        Self {
            server_url_override: persisted
                .server_url_override
                .map(|s| normalize_url(&s))
                .filter(|s| !s.is_empty()),
            auth_token: persisted.auth_token.filter(|s| !s.is_empty()),
            persist: true,
        }
    }

    pub fn default_api_base() -> String {
        if let Ok(env) = std::env::var("ATLAS_API") {
            let norm = normalize_url(&env);
            if !norm.is_empty() {
                return norm;
            }
        }
        DEFAULT_SERVER_URL.to_string()
    }

    pub fn api_base(&self) -> String {
        self.server_url_override
            .clone()
            .unwrap_or_else(Self::default_api_base)
    }

    pub fn ws_url(&self) -> String {
        ws_url_for(&self.api_base())
    }

    pub fn is_overridden(&self) -> bool {
        self.server_url_override.is_some()
    }

    pub fn set_server_url(&mut self, url: Option<&str>) {
        let next = url
            .map(normalize_url)
            .filter(|s| !s.is_empty());
        self.server_url_override = next;
        self.save();
    }

    pub fn auth_token(&self) -> Option<&str> {
        self.auth_token.as_deref()
    }

    pub fn set_auth_token(&mut self, token: Option<String>) {
        self.auth_token = token.filter(|s| !s.is_empty());
        self.save();
    }

    fn save(&self) {
        if !self.persist {
            return;
        }
        let Some(path) = config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let payload = PersistedConfig {
            server_url_override: self.server_url_override.clone(),
            auth_token: self.auth_token.clone(),
        };
        if let Ok(json) = serde_json::to_string_pretty(&payload) {
            let _ = fs::write(path, json);
        }
    }
}

pub fn normalize_url(url: &str) -> String {
    url.trim().trim_end_matches('/').to_string()
}

pub fn ws_url_for(api_base: &str) -> String {
    let base = normalize_url(api_base);
    if let Some(rest) = base.strip_prefix("https://") {
        format!("wss://{rest}/ws")
    } else if let Some(rest) = base.strip_prefix("http://") {
        format!("ws://{rest}/ws")
    } else if base.starts_with("ws://") || base.starts_with("wss://") {
        format!("{base}/ws")
    } else {
        format!("wss://{base}/ws")
    }
}

fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("atlas_rune").join("config.json"))
}
