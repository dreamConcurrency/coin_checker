use tokio;
use std::env;
use std::process;
use coin_checker::{Config};
use coin_checker::{fetch_crypto_currency_price};


#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let api_key = env::var("API_KEY").expect("API_KEY not set");
    let args: Vec<String> = env::args().collect();

    let config = Config::parse_args(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    let handle = tokio::spawn(fetch_crypto_currency_price(api_key, config.coin));

    match handle.await {
        Ok(Ok(())) => {},
        Ok(Err(e)) => eprintln!("{:?}", e),
        Err(e) => eprintln!("{:?}", e),
    }

    println!("Your data was saved at file.")
}
