use anyhow::Result;
use log::info;
use osxf_core::config::AppConfig;

fn config_path() -> String {
    std::env::var("OSXF_CONFIG").unwrap_or_else(|_| "config.toml".to_string())
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    info!("OSXF starting…");
    let cfg = AppConfig::from_file(&config_path())?;

    // L1: Telegram startup ping (through layers)
    osxf_layers::l1_telegram::startup_ping(&cfg).await?;

    info!("OSXF up ✅");
    Ok(())
}
