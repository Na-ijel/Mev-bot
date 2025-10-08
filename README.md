# MEV Bot

A high-performance, low-latency MEV bot for Ethereum mempool monitoring and Flashbots bundle submission.

## Features
- Sub-10ms reaction time from trigger to bundle submission
- Monitors mempool for a specific LURE_ADDRESS
- Pre-configured, signed counter-trade transaction
- Secure private key handling via .env
- Flashbots Protect RPC bundle submission
- Async, zero-allocation critical path

## Setup

1. **Clone the repo**
2. **Copy and edit .env**
	```sh
	cp .env.example .env
	# Edit .env with your Infura/Alchemy keys, private key, and addresses
	```
3. **Build**
	```sh
	cargo build --release
	```
4. **Run**
	```sh
	./target/release/mev-bot
	```

## Security
- Never commit your `.env` or private key
- Use a secure secrets manager in production

## Dependencies
- Rust 1.70+
- See `Cargo.toml` for full dependency list

## Notes
- Only listens for transactions from the configured LURE_ADDRESS
- All critical logic is async and optimized for latency
- For production, use a dedicated, low-latency node endpoint
# Mev-bot