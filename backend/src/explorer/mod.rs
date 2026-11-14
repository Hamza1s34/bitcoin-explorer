//! Mainnet explorer service, bounded public data caches and API routes.

mod aml;
mod market;
pub mod models;

use crate::{
    AppState, bitcoin as protocol,
    providers::{Error, Method, Providers, Source},
};
use axum::{
    Json, Router,
    extract::{ConnectInfo, Path, Query, Request, State},
    http::{HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use models::*;
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::json;
use std::{
    future::Future,
    hash::{DefaultHasher, Hash, Hasher},
    net::SocketAddr,
    time::Duration,
};
use tokio::sync::Mutex;

pub struct Explorer {
    pub(crate) providers: Providers,
    cache: ConnectionManager,
    locks: [Mutex<()>; 64],
}

impl Explorer {
    pub fn new(providers: Providers, cache: ConnectionManager) -> Self {
        Self {
            providers,
            cache,
            locks: std::array::from_fn(|_| Mutex::new(())),
        }
    }

    pub(crate) async fn cached<
        T: Serialize + DeserializeOwned,
        F: Future<Output = Result<T, Error>>,
    >(
        &self,
        key: String,
        ttl: u64,
        load: F,
    ) -> Result<T, Error> {
        let key = format!("qb:explorer:v1:mainnet:{key}");
        let read = async {
            let mut connection = self.cache.clone();
            let value: Option<String> = redis::cmd("GET")
                .arg(&key)
                .query_async(&mut connection)
                .await
                .map_err(|_| Error::CacheUnavailable)?;
            Ok::<_, Error>(value.and_then(|value| serde_json::from_str::<T>(&value).ok()))
        };
        if let Some(value) = read.await? {
            return Ok(value);
        }
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        // Bounded shards coalesce identical misses without an unbounded key/lock map.
        let _guard = self.locks[hasher.finish() as usize % self.locks.len()]
            .lock()
            .await;
        let mut connection = self.cache.clone();
        let cached: Option<String> = redis::cmd("GET")
            .arg(&key)
            .query_async(&mut connection)
            .await
            .map_err(|_| Error::CacheUnavailable)?;
        if let Some(value) = cached.and_then(|value| serde_json::from_str::<T>(&value).ok()) {
            return Ok(value);
        }
        let value = load.await?;
        let serialized = serde_json::to_string(&value).map_err(|_| Error::InvalidResponse)?;
        redis::cmd("SET")
            .arg(&key)
            .arg(serialized)
            .arg("EX")
            .arg(ttl)
            .query_async::<()>(&mut connection)
            .await
            .map_err(|_| Error::CacheUnavailable)?;
        Ok(value)
    }

    async fn stats(&self, height: Option<u32>) -> Option<Snapshot<BlockSummary>> {
        let height = height?;
        let reply = self
            .providers
            .rpc::<RpcStats, _>(
                Method::BlockStats,
                json!([height, ["blockhash", "height", "time", "txs"]]),
                |value| value.valid(height),
            )
            .await
            .ok()?;
        Some(Snapshot::new(
            reply.source,
            BlockSummary {
                hash: reply.value.blockhash,
                height,
                time: reply.value.time,
                transactions: reply.value.txs,
            },
        ))
    }

    async fn fee(&self, target: u16) -> Option<Snapshot<FeeEstimate>> {
        let reply = self
            .providers
            .rpc::<RpcFee, _>(
                Method::SmartFee,
                json!([target, "CONSERVATIVE"]),
                RpcFee::valid,
            )
            .await
            .ok()?;
        Some(Snapshot::new(
            reply.source,
            FeeEstimate {
                requested_blocks: target,
                estimated_blocks: reply.value.blocks,
                sat_vb: reply.value.feerate.map(|fee| fee * 100_000.0),
            },
        ))
    }

    async fn recent_blocks(&self, height: u32) -> Vec<Snapshot<BlockSummary>> {
        // One small indexed response avoids ten simultaneous RPC requests for the same list.
        if let Ok(blocks) = self
            .providers
            .indexed::<Vec<IndexedBlock>, _>(&format!("blocks/{height}"), |values| {
                values.len() == 10.min(height as usize + 1)
                    && values.iter().enumerate().all(|(index, value)| {
                        height
                            .checked_sub(index as u32)
                            .is_some_and(|expected| value.valid(expected))
                    })
            })
            .await
        {
            return blocks
                .into_iter()
                .map(|value| {
                    Snapshot::new(
                        Source::Blockstream,
                        BlockSummary {
                            hash: value.id,
                            height: value.height,
                            time: value.timestamp,
                            transactions: value.tx_count,
                        },
                    )
                })
                .collect();
        }
        // The existing RPC providers remain a bounded fallback when indexing is unavailable.
        let (a, b, c, d, e, f, g, h, i, j) = tokio::join!(
            self.stats(Some(height)),
            self.stats(height.checked_sub(1)),
            self.stats(height.checked_sub(2)),
            self.stats(height.checked_sub(3)),
            self.stats(height.checked_sub(4)),
            self.stats(height.checked_sub(5)),
            self.stats(height.checked_sub(6)),
            self.stats(height.checked_sub(7)),
            self.stats(height.checked_sub(8)),
            self.stats(height.checked_sub(9))
        );
        [a, b, c, d, e, f, g, h, i, j]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
    }

    pub async fn overview(&self) -> Result<Overview, Error> {
        self.cached("overview:dashboard".into(), 15, async {
            let chain = self
                .providers
                .rpc::<RpcChain, _>(Method::ChainInfo, json!([]), RpcChain::valid)
                .await?;
            let height = chain.value.blocks;
            let (mempool, fees, blocks, latest, epoch) = tokio::join!(
                self.providers
                    .rpc::<RpcMempool, _>(Method::MempoolInfo, json!([]), |value| value.loaded
                        && value.size <= 10_000_000
                        && value.bytes <= 1_000_000_000_000),
                async {
                    let (a, b, c) = tokio::join!(self.fee(2), self.fee(6), self.fee(12));
                    [a, b, c].into_iter().flatten().collect::<Vec<_>>()
                },
                self.recent_blocks(height),
                // Do not nest sharded cache locks inside the overview cache lock.
                self.providers.rpc::<RpcBlock, _>(
                    Method::Block,
                    json!([chain.value.bestblockhash, 1]),
                    |value| value.valid(&chain.value.bestblockhash)
                        && value.header.height == height
                ),
                self.stats(Some(height - height % 2016)),
            );
            let recent_transactions = latest.as_ref().ok().map(|tip| Snapshot {
                network: "mainnet".into(),
                source: tip.source,
                updated_at: crate::providers::now(),
                data: RecentTransactions {
                    block_hash: tip.value.header.hash.clone(),
                    height: tip.value.header.height,
                    txids: tip.value.tx.iter().take(10).cloned().collect(),
                },
            });
            let adjustment = epoch
                .zip(blocks.iter().find(|block| block.data.height == height))
                .map(|(first, tip)| {
                    Snapshot::new(
                        tip.source,
                        Adjustment::from_times(height, first.data.time, tip.data.time),
                    )
                });
            let mut warnings = Vec::new();
            if mempool.is_err() {
                warnings.push("mempool_unavailable".into());
            }
            if fees.len() < 3 {
                warnings.push("some_fee_estimates_unavailable".into());
            }
            if blocks.len() < 10.min(height as usize + 1) {
                warnings.push("some_blocks_unavailable".into());
            }
            if recent_transactions.is_none() {
                warnings.push("recent_transactions_unavailable".into());
            }
            if adjustment.is_none() {
                warnings.push("adjustment_unavailable".into());
            }
            Ok(Overview {
                chain: Snapshot::new(
                    chain.source,
                    ChainInfo {
                        height,
                        best_block_hash: chain.value.bestblockhash,
                        difficulty: chain.value.difficulty,
                    },
                ),
                mempool: mempool.ok().map(|value| {
                    Snapshot::new(
                        value.source,
                        Mempool {
                            transactions: value.value.size,
                            vbytes: value.value.bytes,
                        },
                    )
                }),
                fees,
                blocks,
                recent_transactions,
                adjustment,
                warnings,
            })
        })
        .await
    }

    async fn block_hash(&self, id: &str) -> Result<String, Error> {
        if let Some(hash) = protocol::hash(id) {
            return Ok(hash);
        }
        let height = protocol::height(id).ok_or(Error::InvalidInput)?;
        self.cached(format!("height:{height}"), 15, async {
            self.providers
                .rpc::<String, _>(Method::BlockHash, json!([height]), |hash| {
                    protocol::hash(hash).is_some()
                })
                .await
                .map(|reply| reply.value)
        })
        .await
    }

    pub async fn block(&self, id: &str, offset: usize) -> Result<Snapshot<BlockPage>, Error> {
        if !offset.is_multiple_of(25) || offset > 100_000 {
            return Err(Error::InvalidInput);
        }
        let hash = self.block_hash(id).await?;
        let full: Snapshot<RpcBlock> = self
            .cached(format!("block:{hash}"), 15, async {
                let reply = self
                    .providers
                    .rpc::<RpcBlock, _>(Method::Block, json!([hash, 1]), |value| value.valid(&hash))
                    .await?;
                Ok(Snapshot::new(reply.source, reply.value))
            })
            .await?;
        let (txids, next_offset) = page_slice(&full.data.tx, offset)?;
        Ok(Snapshot {
            network: full.network,
            source: full.source,
            updated_at: full.updated_at,
            data: BlockPage {
                header: full.data.header,
                size: full.data.size,
                weight: full.data.weight,
                transaction_count: full.data.transaction_count,
                txids,
                offset,
                next_offset,
            },
        })
    }

    async fn transaction_data(
        &self,
        id: &str,
        block_hint: Option<&str>,
    ) -> Result<Snapshot<TransactionData>, Error> {
        let txid = protocol::hash(id).ok_or(Error::InvalidInput)?;
        let hint = block_hint
            .map(|hint| protocol::hash(hint).ok_or(Error::InvalidInput))
            .transpose()?;
        self.cached(
            format!("tx:{txid}:{}", hint.as_deref().unwrap_or("any")),
            15,
            async {
                let params = if let Some(hint) = &hint {
                    json!([txid, true, hint])
                } else {
                    json!([txid, true])
                };
                let reply = self
                    .providers
                    .rpc::<RpcTransaction, _>(Method::RawTransaction, params, |value| {
                        value.tx.compute_txid().to_string() == txid
                            && hint
                                .as_ref()
                                .is_none_or(|hint| value.block_hash.as_ref() == Some(hint))
                    })
                    .await?;
                Ok(Snapshot::new(
                    reply.source,
                    TransactionData::from(reply.value),
                ))
            },
        )
        .await
    }

    pub async fn transaction(
        &self,
        id: &str,
        input_offset: usize,
        output_offset: usize,
        block_hint: Option<&str>,
    ) -> Result<Snapshot<TransactionPage>, Error> {
        if !input_offset.is_multiple_of(25)
            || !output_offset.is_multiple_of(25)
            || input_offset > 100_000
            || output_offset > 100_000
        {
            return Err(Error::InvalidInput);
        }
        let full = self.transaction_data(id, block_hint).await?;
        let (inputs, next_input_offset) = page_slice(&full.data.inputs, input_offset)?;
        let (outputs, next_output_offset) = page_slice(&full.data.outputs, output_offset)?;
        let input_count = full.data.inputs.len();
        let output_count = full.data.outputs.len();
        Ok(Snapshot {
            network: full.network,
            source: full.source,
            updated_at: full.updated_at,
            data: TransactionPage {
                transaction: TransactionData {
                    inputs,
                    outputs,
                    ..full.data
                },
                input_count,
                output_count,
                input_offset,
                output_offset,
                next_input_offset,
                next_output_offset,
            },
        })
    }

    pub async fn address(&self, id: &str) -> Result<Snapshot<AddressSummary>, Error> {
        let address = protocol::address(id)
            .ok_or(Error::InvalidInput)?
            .to_string();
        self.cached(format!("address:{address}"), 15, async {
            let raw: IndexedAddress = self
                .providers
                .indexed(&format!("address/{address}"), |value: &IndexedAddress| {
                    value.summary(&address).is_ok()
                })
                .await?;
            Ok(Snapshot::new(Source::Blockstream, raw.summary(&address)?))
        })
        .await
    }

    pub async fn transaction_flow(
        &self,
        id: &str,
        input_offset: usize,
        output_offset: usize,
    ) -> Result<Snapshot<TransactionFlow>, Error> {
        if !input_offset.is_multiple_of(25)
            || !output_offset.is_multiple_of(25)
            || input_offset > 100_000
            || output_offset > 100_000
        {
            return Err(Error::InvalidInput);
        }
        let txid = protocol::hash(id).ok_or(Error::InvalidInput)?;
        // One indexed request supplies all prevouts; expanding a row never needs N+1 RPC calls.
        let full: Snapshot<TransactionFlow> = self
            .cached(format!("tx-flow:{txid}"), 15, async {
                let raw: IndexedTransaction = self
                    .providers
                    .indexed(&format!("tx/{txid}"), |value: &IndexedTransaction| {
                        value.flow(&txid).is_ok()
                    })
                    .await?;
                Ok(Snapshot::new(Source::Blockstream, raw.flow(&txid)?))
            })
            .await?;
        let (inputs, next_input_offset) = page_slice(&full.data.inputs, input_offset)?;
        let (outputs, next_output_offset) = page_slice(&full.data.outputs, output_offset)?;
        Ok(Snapshot {
            data: TransactionFlow {
                inputs,
                outputs,
                input_offset,
                output_offset,
                next_input_offset,
                next_output_offset,
                ..full.data
            },
            ..full
        })
    }

    pub async fn address_history(
        &self,
        id: &str,
        cursor: Option<&str>,
    ) -> Result<Snapshot<AddressHistory>, Error> {
        let address = protocol::address(id)
            .ok_or(Error::InvalidInput)?
            .to_string();
        let cursor = cursor
            .map(|cursor| protocol::hash(cursor).ok_or(Error::InvalidInput))
            .transpose()?;
        self.cached(
            format!(
                "address:{address}:chain:{}",
                cursor.as_deref().unwrap_or("first")
            ),
            15,
            async {
                let path = format!(
                    "address/{address}/txs/chain{}",
                    cursor
                        .as_ref()
                        .map(|cursor| format!("/{cursor}"))
                        .unwrap_or_default()
                );
                let raw: Vec<IndexedTransaction> = self
                    .providers
                    .indexed(&path, |values: &Vec<IndexedTransaction>| {
                        values.len() <= 25
                            && values.iter().all(|value| value.summary(&address).is_ok())
                    })
                    .await?;
                let transactions = raw
                    .iter()
                    .map(|value| value.summary(&address))
                    .collect::<Result<Vec<_>, _>>()?;
                let next_cursor =
                    (transactions.len() == 25).then(|| transactions.last().unwrap().txid.clone());
                Ok(Snapshot::new(
                    Source::Blockstream,
                    AddressHistory {
                        address,
                        transactions,
                        next_cursor,
                    },
                ))
            },
        )
        .await
    }

    pub async fn search(&self, query: &str) -> Result<SearchResult, Error> {
        let query = query.trim();
        if let Some(height) = protocol::height(query) {
            return Ok(SearchResult {
                kind: "block",
                id: height.to_string(),
            });
        }
        if let Some(address) = protocol::address(query) {
            return Ok(SearchResult {
                kind: "address",
                id: address.to_string(),
            });
        }
        let hash = protocol::hash(query).ok_or(Error::InvalidInput)?;
        match self
            .providers
            .rpc::<RpcHeader, _>(Method::BlockHeader, json!([hash, true]), |value| {
                value.valid(&hash)
            })
            .await
        {
            Ok(_) => Ok(SearchResult {
                kind: "block",
                id: hash,
            }),
            Err(Error::NotFound) => {
                self.transaction_data(&hash, None).await?;
                Ok(SearchResult {
                    kind: "transaction",
                    id: hash,
                })
            }
            Err(error) => Err(error),
        }
    }
}

#[derive(Serialize)]
pub struct SearchResult {
    pub kind: &'static str,
    pub id: String,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::InvalidInput => (StatusCode::BAD_REQUEST, "invalid_input"),
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            Self::InvalidResponse => (StatusCode::BAD_GATEWAY, "upstream_invalid_response"),
            Self::RateLimited => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            Self::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, "upstream_unavailable"),
            Self::CacheUnavailable => (StatusCode::SERVICE_UNAVAILABLE, "temporarily_unavailable"),
        };
        let mut response = (status, Json(json!({"status":message}))).into_response();
        if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE {
            response
                .headers_mut()
                .insert("retry-after", HeaderValue::from_static("60"));
        }
        response
    }
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct PageQuery {
    #[serde(default)]
    offset: usize,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct TransactionQuery {
    #[serde(default)]
    input_offset: usize,
    #[serde(default)]
    output_offset: usize,
    block_hash: Option<String>,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct AddressQuery {
    after: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchQuery {
    q: String,
}

type ParsedQuery<T> = Result<Query<T>, axum::extract::rejection::QueryRejection>;
fn query<T>(value: ParsedQuery<T>) -> Result<T, Error> {
    value
        .map(|Query(value)| value)
        .map_err(|_| Error::InvalidInput)
}
async fn deadline<T>(future: impl Future<Output = Result<T, Error>>) -> Result<Json<T>, Error> {
    tokio::time::timeout(Duration::from_secs(25), future)
        .await
        .map_err(|_| Error::Unavailable)?
        .map(Json)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/explorer/overview",
            get(|State(state): State<AppState>| async move {
                deadline(state.explorer.overview()).await
            }),
        )
        .route(
            "/api/v1/explorer/market",
            get(|State(state): State<AppState>| async move { deadline(state.explorer.market()).await }),
        )
        .route(
            "/api/v1/explorer/search",
            get(
                |State(state): State<AppState>, params: ParsedQuery<SearchQuery>| async move {
                    let params = query(params)?;
                    deadline(state.explorer.search(&params.q)).await
                },
            ),
        )
        .route(
            "/api/v1/explorer/blocks/{id}",
            get(
                |State(state): State<AppState>,
                 Path(id): Path<String>,
                 params: ParsedQuery<PageQuery>| async move {
                    let params = query(params)?;
                    deadline(state.explorer.block(&id, params.offset)).await
                },
            ),
        )
        .route(
            "/api/v1/explorer/transactions/{id}",
            get(
                |State(state): State<AppState>,
                 Path(id): Path<String>,
                 params: ParsedQuery<TransactionQuery>| async move {
                    let params = query(params)?;
                    deadline(state.explorer.transaction(
                        &id,
                        params.input_offset,
                        params.output_offset,
                        params.block_hash.as_deref(),
                    ))
                    .await
                },
            ),
        )
        .route(
            "/api/v1/explorer/transactions/{id}/flow",
            get(
                |State(state): State<AppState>, Path(id): Path<String>, params: ParsedQuery<TransactionQuery>| async move {
                    let params = query(params)?;
                    if params.block_hash.is_some() { return Err(Error::InvalidInput); }
                    deadline(state.explorer.transaction_flow(&id, params.input_offset, params.output_offset)).await
                },
            ),
        )
        .route(
            "/api/v1/explorer/addresses/{id}",
            get(
                |State(state): State<AppState>, Path(id): Path<String>| async move {
                    deadline(state.explorer.address(&id)).await
                },
            ),
        )
        .route(
            "/api/v1/explorer/addresses/{id}/aml",
            post(|State(state): State<AppState>, Path(id): Path<String>| async move {
                deadline(state.explorer.address_aml(&id)).await
            }),
        )
        .route(
            "/api/v1/explorer/addresses/{id}/transactions",
            get(
                |State(state): State<AppState>,
                 Path(id): Path<String>,
                 params: ParsedQuery<AddressQuery>| async move {
                    let params = query(params)?;
                    deadline(state.explorer.address_history(&id, params.after.as_deref())).await
                },
            ),
        )
        .route_layer(middleware::from_fn_with_state((), rate_limit))
}

// This fixed-window quota is shared by clients behind the same trusted proxy peer.
// Forwarded headers are intentionally not trusted. Production proxy policy belongs at the edge.
pub(crate) async fn rate_limit(mut request: Request, next: Next) -> Response {
    if request.uri().to_string().len() > 512 {
        return Error::InvalidInput.into_response();
    }
    // State is attached below by the API router; health routes remain independent.
    let Some(cache) = request.extensions_mut().get::<ConnectionManager>().cloned() else {
        return Error::CacheUnavailable.into_response();
    };
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|peer| peer.0.ip().to_string())
        .unwrap_or_else(|| "local".into());
    let mut cache = cache;
    let count: Result<u64,_> = redis::cmd("EVAL").arg("local n=redis.call('INCR',KEYS[1]); if n==1 then redis.call('EXPIRE',KEYS[1],60) end; return n")
        .arg(1).arg(format!("qb:explorer:rate:{peer}")).query_async(&mut cache).await;
    match count {
        Ok(count) if count <= 120 => next.run(request).await,
        Ok(_) => Error::RateLimited.into_response(),
        Err(_) => Error::CacheUnavailable.into_response(),
    }
}
