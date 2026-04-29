// tasks.rs
use cursive::views::TextContent;
use tokio::time::{self, Duration};
use tracing::*;
use std::sync::Arc;
use btclib::types::Transaction;
use crate::core::Core;
use crate::ui::run_ui;
use crate::util::big_mode_btc;

pub async fn update_utxos(core: Arc<Core>) {
   let mut interval = time::interval(Duration::from_secs(20));
   loop {
       interval.tick().await;
       if let Err(e) = core.fetch_utxos().await {
           error!("Failed to update UTXOs: {}", e);
       }
   }
}

pub async fn handle_transactions(
   rx: kanal::AsyncReceiver<Transaction>,
   core: Arc<Core>,
) {
   while let Ok(transaction) = rx.recv().await {
       if let Err(e) = core.send_transaction(transaction).await {
           error!("Failed to send transaction: {}", e);
       }
   }
}

pub async fn ui_task(
   core: Arc<Core>,
   balance_content: TextContent,
) {
   // Since Cursive is blocking and needs a terminal, we run it in spawn_blocking
   // but we wait for it to finish.
   let res = tokio::task::spawn_blocking(move || {
       info!("Running UI");
       run_ui(core, balance_content)
   }).await;

   if let Err(e) = res {
       error!("UI task panicked: {}", e);
   } else if let Ok(Err(e)) = res {
       error!("UI ended with error: {}", e);
   }
}

pub async fn update_balance(
   core: Arc<Core>,
   balance_content: TextContent,
) {
   loop {
       tokio::time::sleep(Duration::from_millis(500)).await;
       info!("updating balance string");
       balance_content.set_content(big_mode_btc(&core));
   }
}
