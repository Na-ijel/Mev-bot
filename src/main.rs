mod config;
mod eth;
mod flashbots;
mod tx_sign;
mod utils;

use crate::config::Config;
use crate::eth::MempoolListener;
use crate::flashbots::FlashbotsClient;
use crate::tx_sign::CounterTrade;
use dotenv::dotenv;
use log::{info, error};
use std::sync::Arc;
use tokio::sync::Mutex;

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() {
    dotenv().ok();
    env_logger::init();

    let config = Config::from_env().expect("Invalid config");
    let fb_client = Arc::new(FlashbotsClient::new(&config));
    let counter_trade = Arc::new(CounterTrade::new(&config));
    let nonce_lock = Arc::new(Mutex::new(0u64));

    let listener = MempoolListener::new(&config).await.expect("WS connect failed");

    info!("MEV bot started, listening for LURE_ADDRESS: {}", config.lure_address);

    listener.run(
        move |tx| {
            let fb_client = fb_client.clone();
            let counter_trade = counter_trade.clone();
            let nonce_lock = nonce_lock.clone();
            let config = config.clone();
            tokio::spawn(async move {
                let start = utils::now_micros();
                match counter_trade.build_signed(&tx, &nonce_lock).await {
                    Ok(signed_tx) => {
                        match fb_client.send_bundle(&signed_tx).await {
                            Ok(res) => {
                                let elapsed = utils::now_micros() - start;
                                info!("Bundle sent! Flashbots result: {:?} ({}μs)", res, elapsed);
                            }
                            Err(e) => error!("Flashbots error: {:?}", e),
                        }
                    }
                    Err(e) => error!("Signing error: {:?}", e),
                }
            });
        }
    ).await;
}
