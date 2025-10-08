use log::info;
use serde_json::json;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use futures_util::stream::StreamExt;
use futures_util::sink::SinkExt;
use crate::config::Config;

pub struct MempoolListener {
    config: Config,
    ws_url: String,
}

impl MempoolListener {
    pub async fn new(config: &Config) -> Result<Self, String> {
        Ok(Self {
            config: config.clone(),
            ws_url: config.infura_wss.clone(),
        })
    }

    pub async fn run<F>(self, mut on_lure_tx: F)
    where
    F: FnMut(serde_json::Value) + Send + 'static + Clone,
    {
        let (ws_stream, _) = connect_async(&self.ws_url).await.expect("WebSocket connect failed");
        let (mut write, mut read) = ws_stream.split();
        let sub = json!({
            "id": 1,
            "method": "eth_subscribe",
            "params": ["newPendingTransactions"]
        });
        write.send(Message::Text(sub.to_string())).await.unwrap();
        info!("Subscribed to newPendingTransactions");
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(txt)) => {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&txt) {
                        if let Some(hash) = val["params"]["result"].as_str() {
                            // Here, fetch tx details and filter by LURE_ADDRESS
                            let config = self.config.clone();
                            let hash = hash.to_string();
                            let mut on_lure_tx = on_lure_tx.clone();
                            tokio::spawn(async move {
                                if let Ok(tx) = super::utils::fetch_tx(&config, &hash).await {
                                    if let Some(from) = tx["from"].as_str() {
                                        if from.to_lowercase() == config.lure_address {
                                            on_lure_tx(tx);
                                        }
                                    }
                                }
                            });
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
