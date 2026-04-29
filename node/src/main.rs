// main.rs
use anyhow::Result;
use btclib::types::Blockchain;
use btclib::util::Saveable;
use std::collections::HashSet;
use std::env;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::{Mutex, RwLock};
use tokio::time::{interval, Duration};

mod handler;

pub struct NodeState {
    pub blockchain: RwLock<Blockchain>,
    pub peer_nodes: Mutex<HashSet<String>>,
}

impl NodeState {
    pub fn new(blockchain: Blockchain, peer_nodes: HashSet<String>) -> Self {
        Self {
            blockchain: RwLock::new(blockchain),
            peer_nodes: Mutex::new(peer_nodes),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut initial_nodes = HashSet::new();
    for arg in env::args().skip(1) {
        initial_nodes.insert(arg);
    }

    let blockchain = if std::path::Path::new("blockchain.cbor").exists() {
        println!("blockchain file exists, loading...");
        let mut bc = Blockchain::load_from_file("blockchain.cbor")?;
        println!("blockchain loaded");
        println!("rebuilding utxos...");
        bc.rebuild_utxos();
        println!("utxos rebuilt");
        println!("checking if target needs to be adjusted...");
        let old_target = bc.target();
        bc.try_adjust_target();
        if bc.target() != old_target {
            println!("target adjusted");
        }
        println!("current target: {}", bc.target());
        bc
    } else {
        println!("blockchain file does not exist!");
        Blockchain::new()
    };

    if initial_nodes.is_empty() {
        println!("no initial nodes provided, starting as a seed node");
    }

    let state = Arc::new(NodeState::new(blockchain, initial_nodes));

    // cleanup mempool every 10 seconds
    let state_clone = state.clone();
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_secs(10));
        loop {
            interval.tick().await;
            println!("cleaning the mempool from old transactions");
            state_clone.blockchain.write().await.cleanup_mempool();
        }
    });

    // save blockchain every 10 seconds
    let state_clone = state.clone();
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_secs(10));
        loop {
            interval.tick().await;
            println!("saving blockchain to drive...");
            state_clone
                .blockchain
                .read()
                .await
                .save_to_file("blockchain.cbor")
                .unwrap();
        }
    });

    let listener = TcpListener::bind("0.0.0.0:9000").await?;
    println!("Listening on 0.0.0.0:9000");

    loop {
        let (socket, _) = listener.accept().await?;
        let state_clone = state.clone();
        tokio::spawn(async move {
            if let Err(e) = handler::handle_connection(socket, state_clone).await {
                eprintln!("Error handling connection: {}", e);
            }
        });
    }
}
