// bin/tx_print.rs
use btclib::types::Transaction;
use btclib::util::Saveable;
use std::env;
use std::process::exit;

fn main() {
    if let Some(arg) = env::args().nth(1) {
        let tx = Transaction::load_from_file(arg).expect("Failed to load transaction");
        println!("Transaction: {:#?}", tx);
    } else {
        eprintln!("Usage: tx_print <tx_file>");
        exit(1);
    }
}