//! Read a price, place an order and see it arrive on the stream of the account.
//!
//! It needs a key. `scripts/test_rust.sh` runs it on a mock exchange.

use std::env;

use anyhow::{bail, Context};
use tradersdk::exchange::{AccountEvent, Amount, ExchangeConfig, OrderRequest};
use tradersdk::{create_exchange, Credentials, ErrorKind, MarketType, OrderSide};

const SYMBOL: &str = "BTC/USDT:USDT";

/// A variable that is set and not empty.
fn variable(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let name = env::var("EXCHANGE").unwrap_or_else(|_| "bybit".to_string());
    let api_key = env::var("API_KEY").context("API_KEY must be set")?;
    let api_secret = env::var("API_SECRET").context("API_SECRET must be set")?;

    let mut config =
        ExchangeConfig::new(MarketType::Swap).credentials(Credentials::new(api_key, api_secret));
    // With one host only, the order would go to the real exchange.
    match (variable("MOCK_HTTP_HOST"), variable("MOCK_WS_HOST")) {
        (Some(http), Some(ws)) => config = config.http_host(http).ws_host(ws),
        (None, None) => {}
        _ => bail!("set both MOCK_HTTP_HOST and MOCK_WS_HOST, or neither"),
    }

    let exchange = create_exchange(&name, config)?;

    let ticker = exchange.ticker(SYMBOL).await?;
    match ticker.last {
        Some(last) => println!("last price {last}"),
        None => println!("last price none"),
    }

    exchange.connect_orders().await?;
    let mut events = exchange.account_events(128).await?;

    // An id of your own finds the order even when its answer is lost. Each
    // exchange has its own rule for the shape of it.
    let rule = exchange.order_rules().client_id;
    let client_id = rule.context("no client order ids here")?.generate();
    let size = Amount::Base("0.001".parse().context("valid decimal quantity")?);
    let order = OrderRequest::market(SYMBOL, OrderSide::Buy, size).client_order_id(&client_id);

    let placed = match exchange.place_order(&order).await {
        Ok(placed) => placed,
        Err(error) if error.kind() == ErrorKind::OutcomeUnknown => {
            let id = error.client_order_id().unwrap_or(&client_id);
            println!("look the order up before a new one: {id}");
            return Err(error.into());
        }
        Err(error) => return Err(error.into()),
    };
    println!("order {}", placed.order_id);

    while let Some(event) = events.recv().await {
        match event {
            AccountEvent::Fill(fill) if fill.order_id == placed.order_id => {
                println!("bought {} at {}", fill.quantity, fill.price);
                return Ok(());
            }
            // The fill may be among the events that were lost.
            AccountEvent::Reconnected => {
                bail!("the connection was lost: look up order {}", placed.order_id)
            }
            AccountEvent::Closed(error) => return Err(error.into()),
            _ => {}
        }
    }

    bail!(
        "account event stream ended before fill for order {}",
        placed.order_id
    )
}
