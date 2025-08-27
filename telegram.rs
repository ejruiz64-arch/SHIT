use anyhow::{bail, Result};
use reqwest::Client;

pub async fn send_message(token: &str, chat_id: &str, text: &str) -> Result<()> {
    let url = format!("https://api.telegram.org/bot{}/sendMessage", token);
    let client = Client::new();
    let resp = client
        .post(&url)
        .form(&[("chat_id", chat_id), ("text", text)])
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        bail!("Telegram API error: {} — {}", status, body);
    }
    Ok(())
}
