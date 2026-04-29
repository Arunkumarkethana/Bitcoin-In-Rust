// bin/block_print.rs
use btclib::types::Block;
use btclib::util::Saveable;
use std::env;
use std::process::exit;

fn main() {
    if let Some(arg) = env::args().nth(1) {
        let block = Block::load_from_file(arg).expect("Failed to load block");
        println!("Block: {:#?}", block);
    } else {
        eprintln!("Usage: block_print <block_file>");
        exit(1);
    }
}