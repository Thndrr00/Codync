#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

use serde_json::{Value, json};

/// How a coin is quoted by an exchange.
pub const EXCHANGES: [&str; 2] = ["Coinbase", "OKX"];

/// The coins offered before anyone picks any.
pub const DEFAULT_COINS: [&str; 3] = ["BTC", "ETH", "SOL"];

/// The most coins the card keeps.
pub const MAX_COINS: usize = 8;

/// A ticker symbol longer than this is not one.
pub const MAX_SYMBOL: usize = 10;

/// Hourly closes kept for the curve.
pub const CANDLES: usize = 24;

/// The currency OKX quotes dollars in.
pub const OKX_DOLLAR: &str = "USDT";

/// How far a coin must move to raise an alert when none is chosen, in percent.
pub const DEFAULT_ALERT_PERCENT: f64 = 5.0;

/// The currencies the card writes.
pub const CURRENCIES: [&str; 2] = ["EUR", "USD"];

/// One coin: its price now and 24 hours ago, and the curve if it was read.
#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    pub symbol: String,
    pub price: f64,
    pub open_24h: f64,
    /// Hourly closes, oldest first; empty until the candles are read.
    pub spark: Vec<f64>,
}

/// The 24-hour change, in percent.
pub fn change(symbol: &str, price: f64, open_24h: f64) -> f64 {
    let _ = symbol;
    if open_24h <= 0.0 { 0.0 } else { (price - open_24h) / open_24h * 100.0 }
}

/// Whether a coin rose, fell or stayed.
pub fn direction(change: f64) -> &'static str {
    if change > 0.0 {
        "up"
    } else if change < 0.0 {
        "down"
    } else {
        "flat"
    }
}

/// The change as a person reads it: "+2.35%" / "-0.40%" / "0.00%".
pub fn change_label(change: f64) -> String {
    format!("{}{:.2}%", if change > 0.0 { "+" } else { "" }, change)
}

/// The trading pair for a coin on an exchange. OKX quotes dollars in USDT.
pub fn pair(exchange: &str, symbol: &str, currency: &str) -> String {
    if exchange == "OKX" && currency == "USD" {
        return format!("{symbol}-{OKX_DOLLAR}");
    }
    format!("{symbol}-{currency}")
}

/// The ticker URL of a pair.
pub fn ticker_url(exchange: &str, pair: &str) -> String {
    if exchange == "OKX" {
        format!("https://www.okx.com/api/v5/market/ticker?instId={pair}")
    } else {
        format!("https://api.exchange.coinbase.com/products/{pair}/stats")
    }
}

/// The candles URL of a pair.
pub fn candles_url(exchange: &str, pair: &str) -> String {
    if exchange == "OKX" {
        format!("https://www.okx.com/api/v5/market/candles?instId={pair}&bar=1H&limit={CANDLES}")
    } else {
        format!("https://api.exchange.coinbase.com/products/{pair}/candles?granularity=3600")
    }
}

/// The coin's page on the exchange.
pub fn trade_url(exchange: &str, pair: &str) -> String {
    if exchange == "OKX" {
        format!("https://www.okx.com/trade-spot/{}", pair.to_lowercase())
    } else {
        format!("https://www.coinbase.com/advanced-trade/spot/{pair}")
    }
}

/// A number the API may send as a JSON number or as text.
pub fn number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| value.as_str()?.trim().parse().ok())
}

/// The (price, price 24 h ago) from a ticker answer.
pub fn parse_ticker(exchange: &str, data: &Value) -> Option<(f64, f64)> {
    if exchange == "OKX" {
        if data.get("code").and_then(Value::as_str) != Some("0") {
            return None;
        }
        let row = data.get("data")?.as_array()?.first()?;
        return Some((number(row.get("last")?)?, number(row.get("open24h")?)?));
    }
    Some((number(data.get("last")?)?, number(data.get("open")?)?))
}

/// The hourly closes, oldest first. Both exchanges send newest first and the close at index four.
pub fn parse_candles(exchange: &str, data: &Value) -> Vec<f64> {
    let rows: Vec<&Vec<Value>> = if exchange == "OKX" {
        data.get("data")
            .and_then(Value::as_array)
            .map(|list| list.iter().filter_map(Value::as_array).collect())
            .unwrap_or_default()
    } else {
        data.as_array().map(|list| list.iter().filter_map(Value::as_array).collect()).unwrap_or_default()
    };
    let mut closes: Vec<f64> = rows.iter().take(CANDLES).filter_map(|row| row.get(4).and_then(number)).collect();
    closes.reverse();
    closes
}

/// "btc, Eth;sol" → ["BTC", "ETH", "SOL"]: letters and digits only, no repeats, at most eight.
pub fn parse_coins(raw: &str) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for token in raw.split(|ch: char| !ch.is_alphanumeric()) {
        let symbol = token.to_uppercase();
        if symbol.is_empty() || symbol.len() > MAX_SYMBOL || seen.contains(&symbol) {
            continue;
        }
        seen.push(symbol);
        if seen.len() == MAX_COINS {
            break;
        }
    }
    seen
}

/// The coins the card has, or the defaults when nobody picked any.
pub fn coins_or_default(raw: Option<&str>) -> Vec<String> {
    match raw.map(parse_coins) {
        Some(picked) if !picked.is_empty() => picked,
        _ => DEFAULT_COINS.iter().map(|symbol| (*symbol).to_owned()).collect(),
    }
}

/// The alert threshold: the chosen one when it is positive, five percent otherwise.
pub fn alert_percent(chosen: f64) -> f64 {
    if chosen > 0.0 { chosen } else { DEFAULT_ALERT_PERCENT }
}

/// Whether a move is big enough to raise an alert.
pub fn crossed(change: f64, threshold: f64) -> bool {
    change.abs() >= threshold.abs()
}

/// The coins in the order the card shows them: the one that just alerted first, then the rest as listed.
pub fn ordered<'a>(quotes: &'a [Quote], alert: Option<&str>) -> Vec<&'a Quote> {
    let mut out: Vec<&Quote> = Vec::new();
    if let Some(symbol) = alert {
        if let Some(first) = quotes.iter().find(|quote| quote.symbol == symbol) {
            out.push(first);
        }
    }
    out.extend(quotes.iter().filter(|quote| Some(quote.symbol.as_str()) != alert));
    out
}

/// The price as a person reads it: two decimals under a hundred, none above, and thousands grouped.
pub fn price_label(price: f64) -> String {
    if price.abs() >= 1_000.0 {
        let rounded = price.round() as i64;
        let digits = rounded.abs().to_string();
        let mut grouped = String::new();
        for (index, ch) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index) % 3 == 0 {
                grouped.push(' ');
            }
            grouped.push(ch);
        }
        return if rounded < 0 { format!("-{grouped}") } else { grouped };
    }
    format!("{price:.2}")
}

/// The line a card shows for a coin: "BTC · 42 100 · +2.35%".
pub fn quote_line(symbol: &str, price: f64, change: f64) -> String {
    format!("{symbol} · {} · {}", price_label(price), change_label(change))
}

/// Summary rows for the card.
pub fn summary(quotes: &[Quote], exchange: &str, currency: &str) -> Vec<(&'static str, String)> {
    let up = quotes.iter().filter(|quote| change(&quote.symbol, quote.price, quote.open_24h) > 0.0).count();
    vec![
        ("coins", quotes.len().to_string()),
        ("up", up.to_string()),
        ("exchange", exchange.to_owned()),
        ("currency", currency.to_owned()),
    ]
}

/// The state the card reads.
pub fn state(quotes: &[Quote], exchange: &str, currency: &str, alert: Option<&str>) -> Value {
    let ordered = ordered(quotes, alert);
    json!({
        "exchange": exchange,
        "currency": currency,
        "coins": quotes.len(),
        "up": quotes.iter().filter(|quote| change(&quote.symbol, quote.price, quote.open_24h) > 0.0).count(),
        "rows": ordered.iter().map(|quote| json!({
            "symbol": quote.symbol,
            "price": price_label(quote.price),
            "change": change_label(change(&quote.symbol, quote.price, quote.open_24h)),
            "direction": direction(change(&quote.symbol, quote.price, quote.open_24h)),
            "spark": quote.spark.len(),
        })).collect::<Vec<Value>>(),
        "line": ordered.first().map_or_else(|| "No quotes".to_owned(), |quote| {
            quote_line(&quote.symbol, quote.price, change(&quote.symbol, quote.price, quote.open_24h))
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quote(symbol: &str, price: f64, open: f64) -> Quote {
        Quote { symbol: symbol.to_owned(), price, open_24h: open, spark: Vec::new() }
    }

    #[test]
    fn constants() {
        assert_eq!(EXCHANGES.len(), 2);
        assert_eq!(DEFAULT_COINS, ["BTC", "ETH", "SOL"]);
        assert_eq!(MAX_COINS, 8);
        assert_eq!(MAX_SYMBOL, 10);
        assert_eq!(CANDLES, 24);
        assert_eq!(OKX_DOLLAR, "USDT");
        assert_eq!(CURRENCIES, ["EUR", "USD"]);
    }

    #[test]
    fn the_change_over_a_day() {
        assert!((change("BTC", 102.0, 100.0) - 2.0).abs() < 1e-9);
        assert!((change("BTC", 98.0, 100.0) + 2.0).abs() < 1e-9);
        assert_eq!(change("BTC", 100.0, 100.0), 0.0);
        // an open of zero cannot divide
        assert_eq!(change("BTC", 100.0, 0.0), 0.0);
        assert_eq!(direction(1.0), "up");
        assert_eq!(direction(-1.0), "down");
        assert_eq!(direction(0.0), "flat");
        assert_eq!(change_label(2.345), "+2.35%");
        assert_eq!(change_label(-0.4), "-0.40%");
        assert_eq!(change_label(0.0), "0.00%");
    }

    #[test]
    fn pairs_and_urls() {
        assert_eq!(pair("Coinbase", "BTC", "EUR"), "BTC-EUR");
        assert_eq!(pair("Coinbase", "BTC", "USD"), "BTC-USD");
        // OKX quotes the dollar in USDT
        assert_eq!(pair("OKX", "BTC", "USD"), "BTC-USDT");
        assert_eq!(pair("OKX", "BTC", "EUR"), "BTC-EUR");
        assert!(ticker_url("Coinbase", "BTC-EUR").contains("coinbase.com/products/BTC-EUR/stats"));
        assert!(ticker_url("OKX", "BTC-USDT").contains("okx.com/api/v5/market/ticker?instId=BTC-USDT"));
        assert!(candles_url("Coinbase", "BTC-EUR").contains("granularity=3600"));
        assert!(candles_url("OKX", "BTC-USDT").contains("bar=1H&limit=24"));
        assert_eq!(trade_url("Coinbase", "BTC-EUR"), "https://www.coinbase.com/advanced-trade/spot/BTC-EUR");
        assert_eq!(trade_url("OKX", "BTC-USDT"), "https://www.okx.com/trade-spot/btc-usdt");
    }

    #[test]
    fn numbers_in_either_shape() {
        assert_eq!(number(&json!(42.5)), Some(42.5));
        assert_eq!(number(&json!("42.5")), Some(42.5));
        assert_eq!(number(&json!(" 42.5 ")), Some(42.5));
        assert_eq!(number(&json!("nope")), None);
        assert_eq!(number(&json!(null)), None);
    }

    #[test]
    fn reading_a_ticker() {
        // Coinbase: plain object
        let coinbase = json!({ "last": "102.5", "open": 100.0 });
        assert_eq!(parse_ticker("Coinbase", &coinbase), Some((102.5, 100.0)));
        // OKX: code 0 and a row
        let okx = json!({ "code": "0", "data": [ { "last": "2.5", "open24h": "2.0" } ] });
        assert_eq!(parse_ticker("OKX", &okx), Some((2.5, 2.0)));
        // OKX refuses with a code that is not 0
        let refused = json!({ "code": "51001", "data": [] });
        assert_eq!(parse_ticker("OKX", &refused), None);
        // a missing field
        assert_eq!(parse_ticker("Coinbase", &json!({ "last": "1" })), None);
    }

    #[test]
    fn reading_the_curve() {
        // newest first, close at index four; the answer gives it oldest first
        let coinbase = json!([[3, 0, 0, 0, 30.0], [2, 0, 0, 0, 20.0], [1, 0, 0, 0, 10.0]]);
        assert_eq!(parse_candles("Coinbase", &coinbase), [10.0, 20.0, 30.0]);
        let okx = json!({ "data": [ [ 3, 0, 0, 0, "30" ], [ 2, 0, 0, 0, "20" ] ] });
        assert_eq!(parse_candles("OKX", &okx), [20.0, 30.0]);
        // a short row is skipped, not fatal
        let short = json!([[1, 0], [2, 0, 0, 0, 20.0]]);
        assert_eq!(parse_candles("Coinbase", &short), [20.0]);
        assert!(parse_candles("Coinbase", &json!({})).is_empty());
    }

    #[test]
    fn the_coin_list() {
        assert_eq!(parse_coins("btc, Eth;sol"), ["BTC", "ETH", "SOL"]);
        // no repeats, in the order they came
        assert_eq!(parse_coins("BTC, btc, ETH"), ["BTC", "ETH"]);
        // letters and digits only
        assert_eq!(parse_coins("b$t#c 1inch"), ["BTC", "1INCH"]);
        // a symbol longer than ten letters is not one
        assert_eq!(parse_coins("ABCDEFGHIJK"), Vec::<String>::new());
        assert!(parse_coins("").is_empty());
        // the list stops at eight
        let many = parse_coins("a b c d e f g h i j");
        assert_eq!(many.len(), MAX_COINS);
    }

    #[test]
    fn the_defaults_and_the_alert() {
        assert_eq!(coins_or_default(None), ["BTC", "ETH", "SOL"]);
        assert_eq!(coins_or_default(Some("  ")), ["BTC", "ETH", "SOL"]);
        assert_eq!(coins_or_default(Some("doge")), ["DOGE"]);
        assert_eq!(alert_percent(0.0), DEFAULT_ALERT_PERCENT);
        assert_eq!(alert_percent(-3.0), DEFAULT_ALERT_PERCENT);
        assert_eq!(alert_percent(7.5), 7.5);
        assert!(crossed(5.0, 5.0));
        assert!(crossed(-6.0, 5.0));
        assert!(!crossed(4.9, 5.0));
        assert!(crossed(1.0, -5.0));
    }

    #[test]
    fn the_alerted_coin_comes_first() {
        let quotes = vec![quote("BTC", 100.0, 90.0), quote("ETH", 50.0, 55.0), quote("SOL", 10.0, 10.0)];
        assert_eq!(
            ordered(&quotes, None).iter().map(|quote| quote.symbol.as_str()).collect::<Vec<_>>(),
            ["BTC", "ETH", "SOL"]
        );
        assert_eq!(
            ordered(&quotes, Some("SOL")).iter().map(|quote| quote.symbol.as_str()).collect::<Vec<_>>(),
            ["SOL", "BTC", "ETH"]
        );
        // an unknown symbol leaves the order alone
        assert_eq!(ordered(&quotes, Some("DOGE"))[0].symbol, "BTC");
        // no repeats
        assert_eq!(ordered(&quotes, Some("BTC")).len(), 3);
    }

    #[test]
    fn how_a_price_reads() {
        assert_eq!(price_label(42.5), "42.50");
        assert_eq!(price_label(0.1234), "0.12");
        // thousands are grouped and decimals dropped
        assert_eq!(price_label(42_100.0), "42 100");
        assert_eq!(price_label(1_234_567.0), "1 234 567");
        assert_eq!(price_label(-1_500.0), "-1 500");
        assert_eq!(price_label(999.99), "1000.00");
        assert_eq!(quote_line("BTC", 42_100.0, 2.345), "BTC · 42 100 · +2.35%");
    }

    #[test]
    fn words_and_state() {
        let quotes = vec![quote("BTC", 100.0, 90.0), quote("ETH", 50.0, 55.0)];
        let state = state(&quotes, "Coinbase", "EUR", Some("ETH"));
        assert_eq!(state["coins"], 2);
        assert_eq!(state["up"], 1);
        assert_eq!(state["rows"][0]["symbol"], "ETH");
        assert_eq!(state["rows"][0]["direction"], "down");
        assert_eq!(state["line"], "ETH · 50.00 · -9.09%");
        assert_eq!(summary(&quotes, "Coinbase", "EUR").len(), 4);
        assert_eq!(summary(&quotes, "Coinbase", "EUR")[1].1, "1");
        // nothing yet
        assert_eq!(state(&[], "OKX", "USD", None)["line"], "No quotes");
    }
}
