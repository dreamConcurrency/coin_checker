use std::collections::HashMap;
use std::fs::File;
use std::io::BufWriter;
use anyhow::{Context};
use serde::{Deserialize, Serialize};


const FILE_PATH: &str = "prices.json";

pub struct Config {
    pub coin: Vec<String>
}

impl Config {
    pub fn parse_args(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("not enough arguments");
        }

        let coin = args[1..].iter().map(|arg| Self::resolve_alias(arg)).collect();

        Ok(Config { coin })
    }

    fn resolve_alias(input: &str) -> String {
        match input.trim().to_lowercase().as_str() {
            "bc" | "btc" => "bitcoin".to_string(),
            "et" | "eth" => "ethereum".to_string(),
            "sl" | "sol" => "solana".to_string(),
            other => other.to_string(),
        }
    }
}

#[derive(Deserialize, Debug)]
struct Price {
    usd: f64,
}

type CryptoResponse = HashMap<String, Price>;

pub async fn fetch_crypto_currency_price(
    api_key: String,
    currency: Vec<String>,
) -> anyhow::Result<(), reqwest::Error> {

    let mut results: HashMap<String, f64> = HashMap::new();

    for cn in currency {
        let url = format!(
            "https://api.coingecko.com/api/v3/simple/price?ids={}&vs_currencies=usd&x_cg_demo_api_key={}",
            cn, api_key
        );

        let response = reqwest::get(&url).await?;

        let data: CryptoResponse = response.json().await?;

        if let Some(coin) = data.get(&cn) {
            println!("Coin: {}, Price: {}", cn, coin.usd);
            results.insert(cn, coin.usd);
        } else {
            println!("Coin: {}, No Price Found", cn);
        }
    }

    let _ = save_coins_prices(&results);

    Ok(())
}

fn save_coins_prices<T: Serialize>(data: &T) -> anyhow::Result<(), Box<dyn std::error::Error>> {
    let write_file = File::create(FILE_PATH)
        .with_context(|| format!("The file wasn't created {}", FILE_PATH))?;
    let mut writer = BufWriter::new(write_file);

    serde_json::to_writer_pretty(&mut writer, data)?;

    Ok(())
}