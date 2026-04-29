use btclib::types::Blockchain;
use btclib::util::Saveable;
use btclib::crypto::PublicKey;
use std::fs::File;
use std::path::Path;

fn main() {
    let path = "node/blockchain.cbor";
    if !Path::new(path).exists() {
        println!("Blockchain not found at {}", path);
        return;
    }
    let blockchain = Blockchain::load(File::open(path).unwrap()).unwrap();
    println!("Blockchain height: {}", blockchain.block_height());
    
    let alice_pub = PublicKey::load_from_file("alice.pub.pem").unwrap();
    
    let mut total_sats = 0;
    for (_, (marked, output)) in blockchain.utxos() {
        if output.pubkey == alice_pub && !*marked {
            total_sats += output.value;
        }
    }
    
    println!("Alice's balance: {} satoshis ({} BTC)", total_sats, total_sats as f64 / 100_000_000.0);
}
