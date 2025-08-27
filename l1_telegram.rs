use anyhow::Result;
use chrono::Utc;
use log::info;
use osxf_core::{config::AppConfig, telegram};

/// L1 — Telegram startup ping through core::telegram client.
pub async fn startup_ping(cfg: &AppConfig) -> Result<()> {
    let text = cfg.telegram.test_text.clone()
        .unwrap_or_else(|| format!("OSXF(L1): Telegram online — {}", Utc::now().to_rfc3339()));
    info!("L1: sending Telegram ping to {}", cfg.telegram.chat_id);
    telegram::send_message(&cfg.telegram.token, &cfg.telegram.chat_id, &text).await?;
    info!("L1: ✅ Telegram sent");
    Ok(())
}
