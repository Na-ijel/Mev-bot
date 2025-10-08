use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub infura_wss: String,
    pub flashbots_rpc: String,
    pub private_key: String,
    pub lure_address: String,
    pub counter_contract: String,
    pub counter_function: String,
    pub counter_params: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            infura_wss: env::var("INFURA_WSS").map_err(|_| "INFURA_WSS missing")?,
            flashbots_rpc: env::var("FLASHBOTS_RPC").map_err(|_| "FLASHBOTS_RPC missing")?,
            private_key: env::var("PRIVATE_KEY").map_err(|_| "PRIVATE_KEY missing")?,
            lure_address: env::var("LURE_ADDRESS").map_err(|_| "LURE_ADDRESS missing")?.to_lowercase(),
            counter_contract: env::var("COUNTER_CONTRACT").map_err(|_| "COUNTER_CONTRACT missing")?,
            counter_function: env::var("COUNTER_FUNCTION").map_err(|_| "COUNTER_FUNCTION missing")?,
            counter_params: env::var("COUNTER_PARAMS").map_err(|_| "COUNTER_PARAMS missing")?,
        })
    }
}
