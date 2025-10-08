use crate::config::Config;
use ethers::prelude::*;
use ethers::types::transaction::eip2718::TypedTransaction;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct CounterTrade {
    config: Config,
    wallet: LocalWallet,
}

impl CounterTrade {
    pub fn new(config: &Config) -> Self {
        let wallet: LocalWallet = config.private_key.parse().expect("Invalid private key");
        Self {
            config: config.clone(),
            wallet,
        }
    }

    pub async fn build_signed(&self, _trigger_tx: &serde_json::Value, nonce_lock: &Arc<Mutex<u64>>) -> Result<Vec<u8>, String> {
        // Pre-encode the transaction
        let mut nonce = nonce_lock.lock().await;
        let mut tx: TypedTransaction = TransactionRequest::new()
            .to(self.config.counter_contract.parse::<Address>().unwrap())
            .from(self.wallet.address())
            .data(hex::decode(&self.config.counter_function.trim_start_matches("0x")).unwrap())
            .gas(21000u64)
            .nonce(*nonce)
            .chain_id(1u64)
            .into();
        let sig = self.wallet.sign_transaction(&tx).await.map_err(|e| e.to_string())?;
        let raw_tx = tx.rlp_signed(&sig);
        *nonce += 1;
        Ok(raw_tx.to_vec())
    }
}
