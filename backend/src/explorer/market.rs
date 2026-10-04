//! Public BTC/USD quotes and bounded hourly prices. No user identifiers reach these feeds.
use super::Explorer;
use crate::providers::{Error, MarketFeed, now};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct MarketSnapshot<T> {
    currency: String,
    source: String,
    updated_at: u64,
    data: T,
}
impl<T> MarketSnapshot<T> {
    fn new(source: &str, data: T) -> Self {
        Self {
            currency: "USD".into(),
            source: source.into(),
            updated_at: now(),
            data,
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct Quote {
    price_usd: String,
    market_cap_usd: String,
    circulating_supply: String,
    volume_24h_usd: String,
    change_24h_percent: f64,
}
#[derive(Deserialize)]
struct CoinLore {
    id: String,
    symbol: String,
    price_usd: String,
    market_cap_usd: String,
    csupply: String,
    volume24: serde_json::Number,
    percent_change_24h: String,
}
// Reject exponents, signs and non-finite numbers; preserve original decimal precision.
fn decimal(value: &str, maximum: f64, positive: bool) -> bool {
    let mut pieces = value.split('.');
    let whole = pieces.next().unwrap_or("");
    let fraction = pieces.next();
    !whole.is_empty()
        && value.len() <= 40
        && whole.bytes().all(|c| c.is_ascii_digit())
        && fraction.is_none_or(|part| {
            !part.is_empty() && part.len() <= 18 && part.bytes().all(|c| c.is_ascii_digit())
        })
        && pieces.next().is_none()
        && value.parse::<f64>().is_ok_and(|number| {
            number.is_finite()
                && number <= maximum
                && if positive {
                    number > 0.0
                } else {
                    number >= 0.0
                }
        })
}
fn quote(mut values: Vec<CoinLore>) -> Result<Quote, Error> {
    if values.len() != 1 {
        return Err(Error::InvalidResponse);
    }
    let value = values.pop().ok_or(Error::InvalidResponse)?;
    let volume = value.volume24.to_string();
    let change = value
        .percent_change_24h
        .parse::<f64>()
        .map_err(|_| Error::InvalidResponse)?;
    if value.id != "90" || value.symbol != "BTC" {
        return Err(Error::InvalidResponse);
    }
    validate_quote(Quote {
        price_usd: value.price_usd,
        market_cap_usd: value.market_cap_usd,
        circulating_supply: value.csupply,
        volume_24h_usd: volume,
        change_24h_percent: change,
    })
}
fn validate_quote(value: Quote) -> Result<Quote, Error> {
    if !decimal(&value.price_usd, 1e12, true)
        || !decimal(&value.market_cap_usd, 1e21, true)
        || !decimal(&value.circulating_supply, 21_000_000.0, true)
        || !decimal(&value.volume_24h_usd, 1e21, false)
        || !value.change_24h_percent.is_finite()
        || !(-100.0..=1_000_000.0).contains(&value.change_24h_percent)
    {
        return Err(Error::InvalidResponse);
    }
    Ok(value)
}
#[derive(Deserialize)]
struct CmcResponse {
    status: CmcStatus,
    data: Option<Vec<CmcAsset>>,
}
#[derive(Deserialize)]
struct CmcStatus {
    error_code: serde_json::Value,
}
#[derive(Deserialize)]
struct CmcAsset {
    id: u32,
    symbol: String,
    circulating_supply: serde_json::Number,
    quote: Vec<CmcUsd>,
}
#[derive(Deserialize)]
struct CmcUsd {
    id: u32,
    symbol: String,
    price: serde_json::Number,
    market_cap: serde_json::Number,
    volume_24h: serde_json::Number,
    percent_change_24h: f64,
}
fn cmc_quote(value: CmcResponse) -> Result<Quote, Error> {
    if value.status.error_code.as_u64() != Some(0) && value.status.error_code.as_str() != Some("0")
    {
        return Err(Error::Unavailable);
    }
    let mut assets = value.data.ok_or(Error::InvalidResponse)?;
    if assets.len() != 1 {
        return Err(Error::InvalidResponse);
    }
    let mut asset = assets.pop().ok_or(Error::InvalidResponse)?;
    if asset.id != 1 || asset.symbol != "BTC" || asset.quote.len() != 1 {
        return Err(Error::InvalidResponse);
    }
    let usd = asset.quote.pop().ok_or(Error::InvalidResponse)?;
    if usd.id != 2781 || usd.symbol != "USD" {
        return Err(Error::InvalidResponse);
    }
    validate_quote(Quote {
        price_usd: usd.price.to_string(),
        market_cap_usd: usd.market_cap.to_string(),
        circulating_supply: asset.circulating_supply.to_string(),
        volume_24h_usd: usd.volume_24h.to_string(),
        change_24h_percent: usd.percent_change_24h,
    })
}
#[derive(Serialize, Deserialize)]
pub struct PricePoint {
    time: u64,
    price_usd: String,
}
#[derive(Deserialize)]
struct Kraken {
    error: Vec<String>,
    result: Option<KrakenResult>,
}
#[derive(Deserialize)]
struct KrakenResult {
    #[serde(rename = "XXBTZUSD")]
    candles: Vec<(u64, String, String, String, String, String, String, u64)>,
}
fn chart(value: Kraken, current: u64) -> Result<Vec<PricePoint>, Error> {
    if !value.error.is_empty() {
        return Err(Error::Unavailable);
    }
    let candles = value.result.ok_or(Error::InvalidResponse)?.candles;
    // Kraken can return 720 committed candles plus the current provisional candle.
    if candles.len() > 721 {
        return Err(Error::InvalidResponse);
    }
    let mut previous = None;
    let mut points = Vec::new();
    for (start, _, _, _, close, _, _, _) in candles {
        if start > current
            || !start.is_multiple_of(3600)
            || previous.is_some_and(|last| start <= last)
            || !decimal(&close, 1e12, true)
        {
            return Err(Error::InvalidResponse);
        }
        previous = Some(start);
        let time = start.saturating_add(3600).min(current);
        if time >= current.saturating_sub(86_400)
            && points
                .last()
                .is_none_or(|point: &PricePoint| point.time < time)
        {
            points.push(PricePoint {
                time,
                price_usd: close,
            });
        }
    }
    if !(24..=25).contains(&points.len())
        || points
            .windows(2)
            .any(|pair| pair[1].time - pair[0].time > 3600)
        || points
            .last()
            .is_none_or(|point| current - point.time > 3600)
    {
        return Err(Error::InvalidResponse);
    }
    Ok(points)
}
#[derive(Serialize)]
pub struct Market {
    quote: Option<MarketSnapshot<Quote>>,
    chart: Option<MarketSnapshot<Vec<PricePoint>>>,
    warnings: Vec<String>,
}
impl Explorer {
    async fn market_quote(&self) -> Result<MarketSnapshot<Quote>, Error> {
        let primary = self
            .providers
            .market_json(MarketFeed::CoinMarketCap)
            .await
            .and_then(cmc_quote);
        match primary {
            Ok(value) => Ok(MarketSnapshot::new("coinmarketcap", value)),
            Err(error) => {
                eprintln!("provider=coinmarketcap method=quote error={error:?}");
                Ok(MarketSnapshot::new(
                    "coinlore",
                    quote(self.providers.market_json(MarketFeed::CoinLore).await?)?,
                ))
            }
        }
    }
    pub async fn market(&self) -> Result<Market, Error> {
        let (quote, chart) = tokio::join!(
            self.cached("market:quote".into(), 60, self.market_quote()),
            self.cached("market:chart".into(), 300, async {
                Ok(MarketSnapshot::new(
                    "kraken",
                    chart(self.providers.market_json(MarketFeed::Kraken).await?, now())?,
                ))
            }),
        );
        if quote.is_err() && chart.is_err() {
            return Err(quote.err().unwrap_or(Error::Unavailable));
        }
        let mut warnings = Vec::new();
        if quote.is_err() {
            warnings.push("quote_unavailable".into());
        }
        if chart.is_err() {
            warnings.push("chart_unavailable".into());
        }
        Ok(Market {
            quote: quote.ok(),
            chart: chart.ok(),
            warnings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    #[test]
    fn cmc_quotes_validate_bitcoin_usd_status_and_keep_decimal_precision() {
        let raw = r#"{"status":{"error_code":"0"},"data":[{"id":1,"symbol":"BTC","circulating_supply":20093334,"quote":[{"id":2781,"symbol":"USD","price":85388.98043393242,"market_cap":1715749303778.469,"volume_24h":12360548765.998137,"percent_change_24h":0.64293758}]}]}"#;
        let quote = cmc_quote(serde_json::from_str(raw).unwrap()).unwrap();
        assert_eq!(quote.price_usd,"85388.98043393242");
        assert_eq!(quote.market_cap_usd,"1715749303778.469");
        assert_eq!(quote.circulating_supply,"20093334");
        let valid: Value = serde_json::from_str(raw).unwrap();
        for case in 0..7 {
            let mut value = valid.clone();
            match case {
                0 => value["status"]["error_code"] = json!(1008),
                1 => value["data"][0]["symbol"] = json!("ETH"),
                2 => value["data"][0]["id"] = json!(1027),
                3 => value["data"][0]["quote"][0]["symbol"] = json!("EUR"),
                4 => value["data"][0]["quote"][0]["price"] = json!(-1),
                5 => value["data"][0]["circulating_supply"] = json!(21000001),
                _ => value["data"] = json!([]),
            }
            assert!(cmc_quote(serde_json::from_value(value).unwrap()).is_err());
        }
        let mut numeric = valid; numeric["status"]["error_code"] = json!(0);
        assert!(cmc_quote(serde_json::from_value(numeric).unwrap()).is_ok());
    }
    fn ticker() -> Value {
        json!([{"id":"90", "symbol":"BTC", "price_usd":"85131.76", "market_cap_usd":"1700153768948.50",
            "csupply":"19970852.00", "volume24":14641139151.943691, "percent_change_24h":"0.33"}])
    }
    #[test]
    fn quotes_preserve_decimals_and_reject_bad_data() {
        let parsed = quote(serde_json::from_value(ticker()).unwrap()).unwrap();
        assert_eq!(parsed.market_cap_usd, "1700153768948.50");
        assert_eq!(parsed.circulating_supply, "19970852.00");
        for (field, bad) in [
            ("symbol", "ETH"),
            ("id", "1"),
            ("price_usd", "NaN"),
            ("csupply", "21000001"),
            ("price_usd", "-1"),
            ("market_cap_usd", "1e15"),
            ("percent_change_24h", "inf"),
        ] {
            let mut value = ticker();
            value[0][field] = json!(bad);
            assert!(
                quote(serde_json::from_value(value).unwrap()).is_err(),
                "{field}"
            );
        }
        assert!(quote(Vec::new()).is_err());
        for value in ["", ".1", "1.", "1.2.3", "1e8", "-2", "NaN", "inf"] {
            assert!(!decimal(value, 1e21, false));
        }
    }
    fn candles(current: u64) -> Value {
        json!({"error":[],"result":{"XXBTZUSD":(0..25).map(|i| json!([current - (24-i)*3600,"1","1","1","85000.12","1","1",1])).collect::<Vec<_>>()}})
    }
    #[test]
    fn hourly_chart_is_bounded_ordered_and_fresh() {
        let current = 1_800_001_800;
        let valid = candles(current - 1800);
        let points = chart(serde_json::from_value(valid.clone()).unwrap(), current).unwrap();
        assert_eq!(points.len(), 25);
        assert_eq!(points.last().unwrap().time, current);
        for case in 0..5 {
            let mut value = valid.clone();
            match case {
                0 => value["error"] = json!(["EGeneral:unavailable"]),
                1 => value["result"]["XXBTZUSD"][0][4] = json!("NaN"),
                2 => value["result"]["XXBTZUSD"][1][0] = value["result"]["XXBTZUSD"][0][0].clone(),
                3 => value["result"]["XXBTZUSD"][24][0] = json!(current + 3600),
                _ => value["result"]["XXBTZUSD"] = json!([]),
            }
            assert!(chart(serde_json::from_value(value).unwrap(), current).is_err());
        }
        assert!(chart(serde_json::from_value(valid).unwrap(), current + 90_000).is_err());
        assert!(
            serde_json::from_value::<Kraken>(json!({"error":[],"result":{"ETHUSD":[]}})).is_err()
        );
    }
}
