// app/src/bin/l2_sanity.rs
use anyhow::Result;
use chrono::Utc;

use osxf_core::{
    config::AppConfig,
    ledger::{CsvLedger, LedgerEvent, LedgerSink, Side},
    rpc::RpcHandle,
    wallet::WalletVault,
};

fn main() -> Result<()> {
    // load config at repo root
    let cfg = AppConfig::load_from("config.toml")?;

    // load wallets
    let vault = WalletVault::load(&cfg.wallets.paths, &cfg.wallets.labels)?;

    // connect RPC (chooses first healthy)
    let rpc = RpcHandle::from_endpoints(&cfg.rpc.endpoints, cfg.rpc.timeout_ms)?;

    println!("Loaded wallets:");
    for label in vault.labels() {
        let pk = vault.pubkey_of(label).unwrap();
        let bal = rpc.sync.get_balance(&pk).unwrap_or_default();
        println!("  - {label}: {pk} | balance: {} lamports", bal);
    }

    // ledger append (fake trade)
    let mut ledger = CsvLedger::open(&cfg.ledger.path)?;
    let evt = LedgerEvent {
        ts_utc: Utc::now(),
        wallet_label: vault.primary().label.clone(),
        mint: "TEST_MINT".into(),
        side: Side::Buy,
        qty: 1234.0,
        price_usd: 0.00042,
        tx_sig: if cfg.exec.dry_run { None } else { Some("FAKE_SIG".into()) },
        notes: Some("L2 sanity check".into()),
    };
    ledger.append(&evt)?;

    println!("Ledger append OK → {}", &cfg.ledger.path);
    println!("L2 sanity complete. dry_run={}", cfg.exec.dry_run);
    Ok(())
}
