#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/PortfolioController.swift`: real balances from
//! connected exchange accounts and self-custody wallets, read with read-only keys or a public address.
//!
//! Each exchange has its own credential labels — Coinbase calls them a key name and a private key — and only
//! OKX wants a passphrase. Each wallet knows which coin it holds. A value reads with no decimals above a
//! thousand, two below it, and four for a dust balance. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The exchanges the card can connect, in the order it offers them.
pub const EXCHANGES: [&str; 5] = ["Binance", "OKX", "Bybit", "Kraken", "Coinbase"];

/// The one that also wants a passphrase.
pub const NEEDS_PASSPHRASE: &str = "OKX";

/// The self-custody chains, by the coin they hold.
pub const WALLETS: [(&str, &str); 16] = [
    ("Bitcoin", "BTC"),
    ("Dogecoin", "DOGE"),
    ("Litecoin", "LTC"),
    ("Ethereum", "ETH"),
    ("Polygon", "POL"),
    ("BNB Chain", "BNB"),
    ("Avalanche", "AVAX"),
    ("Arbitrum", "ETH"),
    ("Optimism", "ETH"),
    ("Base", "ETH"),
    ("Solana", "SOL"),
    ("TRON", "TRX"),
    ("XRP Ledger", "XRP"),
    ("Cardano", "ADA"),
    ("Cosmos", "ATOM"),
    ("NEAR", "NEAR"),
];

/// A value of a thousand dollars or more reads with no decimals.
pub const WHOLE_FROM: f64 = 1_000.0;

/// A value under a dollar reads with four decimals, and an amount under one too.
pub const DUST_DECIMALS: usize = 4;

/// One balance the card shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Holding {
    pub symbol: String,
    /// Raw units (BTC, not satoshi).
    pub amount: f64,
    /// The dollar price, filled once the prices are read.
    pub price: f64,
    /// Change against 24 h ago, when the exchange gave one.
    pub change_24h: Option<f64>,
}

/// A holding's worth in dollars.
pub fn value(holding: &Holding) -> f64 {
    holding.amount * holding.price
}

/// What an account holds, in dollars.
pub fn total_value(holdings: &[Holding]) -> f64 {
    holdings.iter().map(value).sum()
}

/// Each holding's share of the account, from 0 to 1, in the order they came.
pub fn allocations(holdings: &[Holding]) -> Vec<(String, f64)> {
    let total = total_value(holdings);
    if total <= 0.0 {
        return Vec::new();
    }
    holdings.iter().map(|holding| (holding.symbol.clone(), value(holding) / total)).collect()
}

/// The holding worth the most, and its share.
pub fn largest(holdings: &[Holding]) -> Option<(&Holding, f64)> {
    let total = total_value(holdings);
    if total <= 0.0 {
        return None;
    }
    let best = holdings
        .iter()
        .max_by(|left, right| value(left).partial_cmp(&value(right)).unwrap_or(std::cmp::Ordering::Equal))?;
    Some((best, value(best) / total))
}

/// Whether an exchange wants a passphrase as well as a key and a secret.
pub fn needs_passphrase(exchange: &str) -> bool {
    exchange == NEEDS_PASSPHRASE
}

/// The label of the first credential field.
pub fn key_label(exchange: &str) -> &'static str {
    if exchange == "Coinbase" { "Key name" } else { "API Key" }
}

/// The label of the second credential field.
pub fn secret_label(exchange: &str) -> &'static str {
    if exchange == "Coinbase" { "Private key" } else { "API Secret" }
}

/// The prefix an exchange's credentials are kept under.
pub fn keychain_prefix(exchange: &str) -> String {
    format!("portfolio-{}", exchange.to_lowercase())
}

/// The coin a self-custody chain holds.
pub fn wallet_symbol(chain: &str) -> Option<&'static str> {
    WALLETS.iter().find(|(name, _)| *name == chain).map(|(_, symbol)| *symbol)
}

/// How many chains hold the same coin.
pub fn chains_for(symbol: &str) -> Vec<&'static str> {
    WALLETS.iter().filter(|(_, known)| *known == symbol).map(|(name, _)| *name).collect()
}

/// A dollar value as the card reads it: no decimals from a thousand, two from one, four below.
pub fn format_value(usd: f64) -> String {
    let decimals = if usd >= WHOLE_FROM {
        0
    } else if usd >= 1.0 {
        2
    } else {
        DUST_DECIMALS
    };
    format!("${usd:.decimals$}")
}

/// An amount of coin as the card reads it: whole coins above a thousand, four decimals from one, six below.
pub fn format_amount(amount: f64) -> String {
    if amount == 0.0 {
        return "0".to_owned();
    }
    if amount >= WHOLE_FROM {
        return format!("{amount:.0}");
    }
    if amount >= 1.0 {
        return format!("{amount:.4}");
    }
    format!("{amount:.6}")
}

/// A change as a person reads it.
pub fn change_label(change: Option<f64>) -> String {
    match change {
        None => "-".to_owned(),
        Some(change) if change > 0.0 => format!("+{change:.2}%"),
        Some(change) => format!("{change:.2}%"),
    }
}

/// The line a card shows: the total and how many accounts feed it.
pub fn portfolio_line(total: f64, accounts: usize) -> String {
    let noun = if accounts == 1 { "account" } else { "accounts" };
    format!("{} · {accounts} {noun}", format_value(total))
}

/// Summary rows for the card.
pub fn summary(holdings: &[Holding], exchanges: usize) -> Vec<(&'static str, String)> {
    vec![
        ("total", format_value(total_value(holdings))),
        ("holdings", holdings.len().to_string()),
        ("exchanges", exchanges.to_string()),
        ("chains", WALLETS.len().to_string()),
    ]
}

/// The state the card reads.
pub fn state(holdings: &[Holding], exchanges: usize) -> Value {
    let allocations = allocations(holdings);
    json!({
        "total": format_value(total_value(holdings)),
        "holdings": holdings.len(),
        "exchanges": exchanges,
        "allocations": allocations.iter().map(|(symbol, share)| json!({ "symbol": symbol, "share": (share * 1000.0).round() / 1000.0 })).collect::<Vec<Value>>(),
        "largest": largest(holdings).map(|(holding, share)| json!({ "symbol": holding.symbol, "share": (share * 1000.0).round() / 1000.0 })),
        "line": portfolio_line(total_value(holdings), exchanges),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holding(symbol: &str, amount: f64, price: f64) -> Holding {
        Holding { symbol: symbol.to_owned(), amount, price, change_24h: None }
    }

    fn book() -> Vec<Holding> {
        vec![holding("BTC", 0.5, 40_000.0), holding("ETH", 4.0, 2_000.0), holding("USDT", 8_000.0, 1.0)]
    }

    #[test]
    fn constants() {
        assert_eq!(EXCHANGES.len(), 5);
        assert_eq!(NEEDS_PASSPHRASE, "OKX");
        assert_eq!(WALLETS.len(), 16);
        assert_eq!(WHOLE_FROM, 1_000.0);
        assert_eq!(DUST_DECIMALS, 4);
    }

    #[test]
    fn what_an_account_is_worth() {
        let book = book();
        assert_eq!(value(&book[0]), 20_000.0);
        assert_eq!(total_value(&book), 36_000.0);
        assert_eq!(total_value(&[]), 0.0);
    }

    #[test]
    fn the_shares() {
        let book = book();
        let shares = allocations(&book);
        assert_eq!(shares.len(), 3);
        // 20 000 of 36 000
        assert!((shares[0].1 - 20_000.0 / 36_000.0).abs() < 1e-9);
        // they add up to one
        let sum: f64 = shares.iter().map(|(_, share)| share).sum();
        assert!((sum - 1.0).abs() < 1e-9);
        // an account worth nothing has no shares to draw
        assert!(allocations(&[]).is_empty());
        assert!(allocations(&[holding("X", 0.0, 100.0)]).is_empty());
        // the largest is the BTC
        let (best, share) = largest(&book).unwrap();
        assert_eq!(best.symbol, "BTC");
        assert!((share - 20_000.0 / 36_000.0).abs() < 1e-9);
        assert!(largest(&[]).is_none());
    }

    #[test]
    fn the_exchanges_credentials() {
        assert!(needs_passphrase("OKX"));
        assert!(!needs_passphrase("Binance"));
        // Coinbase calls its pair a key name and a private key
        assert_eq!(key_label("Coinbase"), "Key name");
        assert_eq!(secret_label("Coinbase"), "Private key");
        // the rest are an API key and a secret
        assert_eq!(key_label("Kraken"), "API Key");
        assert_eq!(secret_label("Kraken"), "API Secret");
        // kept under a per-exchange prefix
        assert_eq!(keychain_prefix("OKX"), "portfolio-okx");
        assert_eq!(keychain_prefix("Coinbase"), "portfolio-coinbase");
    }

    #[test]
    fn the_wallets() {
        assert_eq!(wallet_symbol("Bitcoin"), Some("BTC"));
        assert_eq!(wallet_symbol("BNB Chain"), Some("BNB"));
        assert_eq!(wallet_symbol("XRP Ledger"), Some("XRP"));
        assert_eq!(wallet_symbol("Nope"), None);
        // several chains hold ETH
        let eth = chains_for("ETH");
        assert_eq!(eth.len(), 4);
        assert!(eth.contains(&"Arbitrum"));
        assert!(eth.contains(&"Base"));
        assert_eq!(chains_for("BTC"), ["Bitcoin"]);
        assert!(chains_for("NOPE").is_empty());
        // every chain names a coin
        for (chain, symbol) in WALLETS {
            assert_eq!(wallet_symbol(chain), Some(symbol));
        }
    }

    #[test]
    fn how_a_value_reads() {
        // from a thousand: no decimals
        assert_eq!(format_value(36_000.0), "$36000");
        assert_eq!(format_value(1_000.0), "$1000");
        // from one: two
        assert_eq!(format_value(999.5), "$999.50");
        assert_eq!(format_value(1.0), "$1.00");
        // below one: four, for a dust balance
        assert_eq!(format_value(0.1234), "$0.1234");
        assert_eq!(format_value(0.0), "$0.0000");
    }

    #[test]
    fn how_an_amount_reads() {
        assert_eq!(format_amount(0.0), "0");
        // whole coins above a thousand
        assert_eq!(format_amount(12_345.6), "12346");
        // four decimals from one
        assert_eq!(format_amount(4.0), "4.0000");
        assert_eq!(format_amount(0.5), "0.500000");
        assert_eq!(format_amount(1.0), "1.0000");
    }

    #[test]
    fn a_change_reads_with_its_sign() {
        assert_eq!(change_label(None), "-");
        assert_eq!(change_label(Some(2.5)), "+2.50%");
        assert_eq!(change_label(Some(-0.4)), "-0.40%");
        assert_eq!(change_label(Some(0.0)), "0.00%");
    }

    #[test]
    fn words_and_state() {
        let book = book();
        assert_eq!(portfolio_line(36_000.0, 2), "$36000 · 2 accounts");
        assert_eq!(portfolio_line(36_000.0, 1), "$36000 · 1 account");
        let state = state(&book, 2);
        assert_eq!(state["total"], "$36000");
        assert_eq!(state["holdings"], 3);
        assert_eq!(state["exchanges"], 2);
        assert_eq!(state["allocations"].as_array().unwrap().len(), 3);
        assert_eq!(state["largest"]["symbol"], "BTC");
        assert_eq!(summary(&book, 2).len(), 4);
        assert_eq!(summary(&book, 2)[2].1, "2");
        // nothing yet
        assert_eq!(state(&[], 0)["largest"], Value::Null);
    }
}
