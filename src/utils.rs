use crate::config::Config;
use reqwest::Client;
use std::time::{SystemTime, UNIX_EPOCH};

pub async fn fetch_tx(config: &Config, hash: &str) -> Result<serde_json::Value, String> {
    let client = Client::new();
    let req = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "eth_getTransactionByHash",
        "params": [hash]
    });
    let res = client.post(config.infura_wss.replace("wss://", "https://"))
        .json(&req)
        .send().await.map_err(|e| e.to_string())?;
    let val = res.json::<serde_json::Value>().await.map_err(|e| e.to_string())?;
    Ok(val["result"].clone())
}

pub fn now_micros() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_micros()
}
