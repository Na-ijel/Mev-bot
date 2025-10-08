use crate::config::Config;
use log::{info, error};
use reqwest::Client;

pub struct FlashbotsClient {
    client: Client,
    rpc_url: String,
}

impl FlashbotsClient {
    pub fn new(config: &Config) -> Self {
        Self {
            client: Client::new(),
            rpc_url: config.flashbots_rpc.clone(),
        }
    }

    pub async fn send_bundle(&self, signed_tx: &Vec<u8>) -> Result<serde_json::Value, String> {
        let tx_hex = format!("0x{}", hex::encode(signed_tx));
        let bundle = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "eth_sendBundle",
            "params": [{
                "txs": [tx_hex],
                "blockNumber": null,
                "minTimestamp": null,
                "maxTimestamp": null,
                "revertingTxHashes": []
            }]
        });
        let res = self.client.post(&self.rpc_url)
            .json(&bundle)
            .send().await.map_err(|e| e.to_string())?;
        let val = res.json::<serde_json::Value>().await.map_err(|e| e.to_string())?;
        Ok(val)
    }
}
