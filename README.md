# Coin Checker 🪙
simple CLI to check your favorite crypto coins prices written in Rust.

## Features
1. Simple
2. Fast & Lightweight
3. Save full response to JSON
4. Support shortcuts

## Getting started

1. Clone repository
```bash
git clone git@github.com:dreamConcurrency/coin_checker.git
cd coin_checker
```

2. Get API key - https://www.coingecko.com/
create .env file in project root and add this:
```dotenv
API_KEY=YOUR_API_KEY
```

3. Run program. For example you want to search prices for Bitcoin, Solana and Ethereum.

```bash
cargo run -- btc eth sol
```

### Supported Aliases

| Alias | Coin |
| :--- | :--- |
| `bc`, `btc` | Bitcoin (`bitcoin`) |
| `et`, `eth` | Ethereum (`ethereum`) |
| `sl`, `sol` | Solana (`solana`) |

You can add more aliases it depends on coin you follow.

## Short notes about this project
I learned a lot doing this project. 
1. How to make async HTTP request and get response.
2. How to parse JSON and print value.
3. How to parse arguments and use it instead of user input.
4. How to structure project using main.rs and lib.rs files.