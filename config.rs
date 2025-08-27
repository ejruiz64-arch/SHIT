// core/src/config.rs
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramConfig {
    pub token: String,
    pub chat_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcConfig {
    pub endpoints: Vec<String>,
    pub timeout_ms: u64,
    pub retry: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletsConfig {
    pub paths: Vec<String>,
    pub labels: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerConfig {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecConfig {
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub telegram: TelegramConfig,
    pub rpc: RpcConfig,
    pub wallets: WalletsConfig,
    pub ledger: LedgerConfig,
    pub exec: ExecConfig,
}

impl AppConfig {
    pub fn from_file(path: &str) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("read {}", path))?;
        let cfg: AppConfig = toml::from_str(&raw).context("parse TOML")?;
        if let Some(labels) = &cfg.wallets.labels {
            if labels.len() != cfg.wallets.paths.len() {
                anyhow::bail!("wallets.labels length must equal wallets.paths length");
            }
        }
        Ok(cfg)
    }

    // alias to keep older call sites working
    pub fn load_from(path: &str) -> Result<Self> {
        Self::from_file(path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramConfig {
    pub token: String,
    pub chat_id: String,
    #[serde(default)]
    pub test_text: Option<String>, // <- added, optional for backward compatibility
}
