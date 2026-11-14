//! Bounded provider access. Fixed HTTPS destinations; no public RPC proxy.

use reqwest::{Client, Response, header::HeaderValue};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::sync::Semaphore;

pub const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    NotFound,
    Unavailable,
    InvalidResponse,
    RateLimited,
    CacheUnavailable,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Publicnode,
    Tatum,
    Blockstream,
}

pub struct Sourced<T> {
    pub value: T,
    pub source: Source,
}

#[derive(Clone, Copy)]
pub(crate) enum MarketFeed {
    CoinMarketCap,
    CoinLore,
    Kraken,
}
impl MarketFeed {
    fn index(self) -> usize {
        match self {
            Self::CoinMarketCap => 0,
            Self::CoinLore => 1,
            Self::Kraken => 2,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::CoinMarketCap => "coinmarketcap",
            Self::CoinLore => "coinlore",
            Self::Kraken => "kraken",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Method {
    ChainInfo,
    MempoolInfo,
    SmartFee,
    BlockHash,
    BlockStats,
    BlockHeader,
    Block,
    RawTransaction,
    GetTxOut,
    SendRawTransaction,
}

impl Method {
    fn name(self) -> &'static str {
        match self {
            Self::ChainInfo => "getblockchaininfo",
            Self::MempoolInfo => "getmempoolinfo",
            Self::SmartFee => "estimatesmartfee",
            Self::BlockHash => "getblockhash",
            Self::BlockStats => "getblockstats",
            Self::BlockHeader => "getblockheader",
            Self::Block => "getblock",
            Self::RawTransaction => "getrawtransaction",
            Self::GetTxOut => "gettxout",
            Self::SendRawTransaction => "sendrawtransaction",
        }
    }
}

struct Endpoint {
    url: String,
    source: Source,
    unavailable_until: AtomicU64,
}

pub struct Providers {
    client: Client,
    rpc: [Endpoint; 2],
    index_url: String,
    index_unavailable_until: AtomicU64,
    market_unavailable_until: [AtomicU64; 3],
    tatum_key: Option<HeaderValue>,
    next_id: AtomicU64,
    requests: Semaphore,
    aml_requests: Semaphore,
}

impl Providers {
    #[cfg(test)]
    pub(crate) fn mocked(url: &str) -> Self {
        Self::with_client(Client::new(), [url, url], url, None)
    }

    pub fn new(tatum_key: Option<&str>) -> Result<Self, &'static str> {
        let client = Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(6))
            .pool_max_idle_per_host(4)
            .pool_idle_timeout(Duration::from_secs(60))
            .user_agent("QBitcoin/0.1")
            .build()
            .map_err(|_| "Provider HTTP client could not initialize")?;
        let tatum_key = tatum_key
            .filter(|key| !key.is_empty())
            .map(|key| {
                let mut header = HeaderValue::from_str(key)
                    .map_err(|_| "TATUM_RPC_API_KEY is not a valid header")?;
                header.set_sensitive(true);
                Ok::<_, &'static str>(header)
            })
            .transpose()?;
        Ok(Self::with_client(
            client,
            [
                "https://bitcoin-rpc.publicnode.com",
                "https://bitcoin-mainnet.gateway.tatum.io",
            ],
            "https://blockstream.info/api",
            tatum_key,
        ))
    }

    fn with_client(
        client: Client,
        urls: [&str; 2],
        index_url: &str,
        tatum_key: Option<HeaderValue>,
    ) -> Self {
        Self {
            client,
            rpc: [
                Endpoint {
                    url: urls[0].into(),
                    source: Source::Publicnode,
                    unavailable_until: AtomicU64::new(0),
                },
                Endpoint {
                    url: urls[1].into(),
                    source: Source::Tatum,
                    unavailable_until: AtomicU64::new(0),
                },
            ],
            index_url: index_url.into(),
            index_unavailable_until: AtomicU64::new(0),
            market_unavailable_until: std::array::from_fn(|_| AtomicU64::new(0)),
            tatum_key,
            next_id: AtomicU64::new(1),
            requests: Semaphore::new(4),
            aml_requests: Semaphore::new(1),
        }
    }

    pub async fn rpc<T: DeserializeOwned, F: Fn(&T) -> bool + Send + Sync>(
        &self,
        method: Method,
        params: Value,
        validate: F,
    ) -> Result<Sourced<T>, Error> {
        let _permit = tokio::time::timeout(Duration::from_secs(3), self.requests.acquire())
            .await
            .map_err(|_| Error::Unavailable)?
            .map_err(|_| Error::Unavailable)?;
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut failure = Error::Unavailable;
        for endpoint in &self.rpc {
            if endpoint.unavailable_until.load(Ordering::Relaxed) > now() {
                continue;
            }
            let mut request = self
                .client
                .post(&endpoint.url)
                .json(&json!({"jsonrpc":"2.0","id":id,"method":method.name(),"params":params}));
            if endpoint.source == Source::Tatum
                && let Some(key) = &self.tatum_key
            {
                request = request.header("x-api-key", key.clone());
            }
            let result = async {
                let response = request.send().await.map_err(|_| Error::Unavailable)?;
                let reply: RpcReply = bounded_json(response, MAX_RESPONSE_BYTES, true).await?;
                if reply.id.as_u64() != Some(id) {
                    return Err(Error::InvalidResponse);
                }
                if let Some(error) = reply.error {
                    return Err(if matches!(error.code, -5 | -8) {
                        Error::NotFound
                    } else {
                        Error::Unavailable
                    });
                }
                let value: T = serde_json::from_value(reply.result.ok_or(Error::InvalidResponse)?)
                    .map_err(|_| Error::InvalidResponse)?;
                if !validate(&value) {
                    return Err(Error::InvalidResponse);
                }
                Ok(value)
            }
            .await;
            match result {
                Ok(value) => {
                    return Ok(Sourced {
                        value,
                        source: endpoint.source,
                    });
                }
                Err(error) => {
                    // Static categories only: never URLs, request data, response bodies or keys.
                    eprintln!(
                        "provider={:?} method={} error={error:?}",
                        endpoint.source,
                        method.name()
                    );
                    if error != Error::NotFound {
                        endpoint.unavailable_until.store(
                            now() + if error == Error::RateLimited { 60 } else { 5 },
                            Ordering::Relaxed,
                        );
                    }
                    failure = error;
                }
            }
        }
        Err(failure)
    }

    // The dashboard can request only these fixed, keyless public market endpoints.
    pub(crate) async fn market_json<T: DeserializeOwned>(
        &self,
        feed: MarketFeed,
    ) -> Result<T, Error> {
        let cooldown = &self.market_unavailable_until[feed.index()];
        if cooldown.load(Ordering::Relaxed) > now() {
            return Err(Error::Unavailable);
        }
        let _permit = tokio::time::timeout(Duration::from_secs(3), self.requests.acquire())
            .await
            .map_err(|_| Error::Unavailable)?
            .map_err(|_| Error::Unavailable)?;
        let url = match feed {
            MarketFeed::CoinMarketCap => "https://pro-api.coinmarketcap.com/public-api/v3/cryptocurrency/quotes/latest?id=1&convert=USD&aux=circulating_supply".to_owned(),
            MarketFeed::CoinLore => "https://api.coinlore.net/api/ticker/?id=90".to_owned(),
            MarketFeed::Kraken => format!(
                "https://api.kraken.com/0/public/OHLC?pair=XBTUSD&interval=60&since={}",
                now().saturating_sub(86_400) / 3600 * 3600
            ),
        };
        let result = async {
            let response = self
                .client
                .get(url)
                .send()
                .await
                .map_err(|_| Error::Unavailable)?;
            bounded_json(response, 128 * 1024, false).await
        }
        .await;
        if let Err(error) = result.as_ref() {
            cooldown.store(
                now() + if *error == Error::RateLimited { 60 } else { 5 },
                Ordering::Relaxed,
            );
            eprintln!("provider={} method=market error={error:?}", feed.name());
        }
        result
    }

    pub async fn indexed<T: DeserializeOwned, F: Fn(&T) -> bool>(
        &self,
        path: &str,
        validate: F,
    ) -> Result<T, Error> {
        if self.index_unavailable_until.load(Ordering::Relaxed) > now() {
            return Err(Error::Unavailable);
        }
        let _permit = tokio::time::timeout(Duration::from_secs(3), self.requests.acquire())
            .await
            .map_err(|_| Error::Unavailable)?
            .map_err(|_| Error::Unavailable)?;
        let result = async {
            let response = self
                .client
                .get(format!("{}/{}", self.index_url, path))
                .send()
                .await
                .map_err(|_| Error::Unavailable)?;
            let value = bounded_json(response, MAX_RESPONSE_BYTES, false).await?;
            if !validate(&value) {
                return Err(Error::InvalidResponse);
            }
            Ok(value)
        }
        .await;
        if let Err(error) = result {
            eprintln!("provider=blockstream error={error:?}");
            if error != Error::NotFound {
                self.index_unavailable_until.store(
                    now() + if error == Error::RateLimited { 60 } else { 5 },
                    Ordering::Relaxed,
                );
            }
        }
        result
    }

    pub async fn public_aml(&self, address: &str) -> Result<Value, Error> {
        // AML checks have their own small queue so a slow check cannot occupy the RPC slots.
        let _permit = tokio::time::timeout(Duration::from_secs(3), self.aml_requests.acquire())
            .await
            .map_err(|_| Error::Unavailable)?
            .map_err(|_| Error::Unavailable)?;
        let response = self.client.post("https://intelapi.publicaml.org/v2/enrich")
            .timeout(Duration::from_secs(20))
            .json(&json!({"addresses":[{"wallet_address":address,"chain":"BTC"}],"include":["risk","axes","source_of_funds","counterparties"],"top_n":5}))
            .send().await.map_err(|_| Error::Unavailable)?;
        bounded_json(response, 128 * 1024, false).await
    }
}

#[derive(Deserialize)]
struct RpcReply {
    id: Value,
    #[serde(default, deserialize_with = "present_result")]
    result: Option<Value>,
    error: Option<RpcError>,
}

// Preserve an explicitly present null (spent/missing gettxout), while rejecting
// a response that omits both result and error.
fn present_result<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(d).map(Some)
}
#[derive(Deserialize)]
struct RpcError {
    code: i64,
}

async fn bounded_json<T: DeserializeOwned>(
    mut response: Response,
    limit: usize,
    rpc: bool,
) -> Result<T, Error> {
    match response.status().as_u16() {
        200 => {}
        500 if rpc => {}
        404 => return Err(Error::NotFound),
        429 => return Err(Error::RateLimited),
        _ => return Err(Error::Unavailable),
    }
    if response
        .content_length()
        .is_some_and(|length| length > limit as u64)
    {
        return Err(Error::InvalidResponse);
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| Error::Unavailable)? {
        if bytes.len().saturating_add(chunk.len()) > limit {
            return Err(Error::InvalidResponse);
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| Error::InvalidResponse)
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Json, Router,
        http::StatusCode,
        routing::{get, post},
    };
    use std::sync::{Arc, atomic::AtomicUsize};

    async fn mock(router: Router) -> (String, tokio::task::JoinHandle<()>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });
        (url, task)
    }

    #[tokio::test]
    async fn invalid_network_and_wrong_rpc_ids_fall_back() {
        let (primary, a) = mock(Router::new().route(
            "/",
            post(|Json(request): Json<Value>| async move {
                Json(json!({"id":request["id"],"result":{"chain":"test"},"error":null}))
            }),
        ))
        .await;
        let (fallback, b) = mock(Router::new().route(
            "/",
            post(|Json(request): Json<Value>| async move {
                Json(json!({"id":request["id"],"result":{"chain":"main"},"error":null}))
            }),
        ))
        .await;
        let providers =
            Providers::with_client(Client::new(), [&primary, &fallback], &primary, None);
        let reply: Sourced<Value> = providers
            .rpc(Method::ChainInfo, json!([]), |value: &Value| {
                value["chain"] == "main"
            })
            .await
            .unwrap();
        assert_eq!(reply.source, Source::Tatum);
        assert!(providers.rpc[0].unavailable_until.load(Ordering::Relaxed) > now());
        a.abort();
        b.abort();
        let (wrong_id, c) = mock(Router::new().route(
            "/",
            post(|| async { Json(json!({"id":999,"result":42,"error":null})) }),
        ))
        .await;
        let providers =
            Providers::with_client(Client::new(), [&wrong_id, &wrong_id], &wrong_id, None);
        assert!(matches!(
            providers
                .rpc::<u64, _>(Method::BlockHash, json!([]), |_| true)
                .await,
            Err(Error::InvalidResponse)
        ));
        c.abort();
    }

    #[tokio::test]
    async fn rate_limits_are_cooled_down_and_not_retried_indefinitely() {
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let (url, task) = mock(Router::new().route(
            "/",
            post(move || {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::Relaxed);
                    StatusCode::TOO_MANY_REQUESTS
                }
            }),
        ))
        .await;
        let providers = Providers::with_client(Client::new(), [&url, &url], &url, None);
        assert!(matches!(
            providers
                .rpc::<Value, _>(Method::ChainInfo, json!([]), |_| true)
                .await,
            Err(Error::RateLimited)
        ));
        assert!(matches!(
            providers
                .rpc::<Value, _>(Method::ChainInfo, json!([]), |_| true)
                .await,
            Err(Error::Unavailable)
        ));
        assert_eq!(calls.load(Ordering::Relaxed), 2);
        task.abort();
    }

    #[tokio::test]
    async fn timeout_malformed_json_and_oversized_bodies_fail_safely() {
        let (url, task) = mock(
            Router::new()
                .route(
                    "/",
                    get(|| async {
                        tokio::time::sleep(Duration::from_secs(1)).await;
                        "{}"
                    }),
                )
                .route("/bad", get(|| async { "not-json" }))
                .route("/large", get(|| async { "x".repeat(128) })),
        )
        .await;
        let client = Client::builder()
            .timeout(Duration::from_millis(30))
            .build()
            .unwrap();
        assert!(client.get(&url).send().await.is_err());
        assert!(matches!(
            bounded_json::<Value>(
                Client::new()
                    .get(format!("{url}/bad"))
                    .send()
                    .await
                    .unwrap(),
                100,
                false
            )
            .await,
            Err(Error::InvalidResponse)
        ));
        assert!(matches!(
            bounded_json::<Value>(
                Client::new()
                    .get(format!("{url}/large"))
                    .send()
                    .await
                    .unwrap(),
                32,
                false
            )
            .await,
            Err(Error::InvalidResponse)
        ));
        task.abort();
    }
}
