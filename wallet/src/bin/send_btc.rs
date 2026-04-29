// send_btc.rs
use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::info;

use wallet::core::Core;
use wallet::util::{setup_panic_hook, setup_tracing};
use btclib::crypto::PublicKey;
use btclib::util::Saveable;

#[derive(Parser)]
struct Args {
   #[arg(short, long, value_name = "FILE", default_value_os_t = PathBuf::from("wallet_config.toml"))]
   config: PathBuf,

   #[arg(short, long)]
   to: PathBuf,

   #[arg(short, long)]
   amount: f64,
}

#[tokio::main]
async fn main() -> Result<()> {
   setup_tracing()?;
   setup_panic_hook();

   let args = Args::parse();

   info!("Loading wallet...");
   let mut core = Core::load(args.config).await?;
   
   // Connect to node
   let (tx_sender, _rx) = kanal::bounded(1);
   core.tx_sender = tx_sender;
   let core = Arc::new(core);

   info!("Syncing UTXOs from node...");
   core.fetch_utxos().await?;

   let recipient = PublicKey::load_from_file(args.to)?;
   let amount_sats = (args.amount * 100_000_000.0) as u64;

   info!("Creating transaction for {} BTC ({} satoshis)...", args.amount, amount_sats);
   
   let transaction = core.create_transaction(&recipient, amount_sats)?;
   
   info!("Broadcasting transaction to node...");
   core.send_transaction(transaction).await?;

   println!("✅ Success! Sent {} BTC to your friend!", args.amount);
   Ok(())
}
