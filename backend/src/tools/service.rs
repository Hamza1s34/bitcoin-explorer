use super::ToolError;
use crate::{
    AppState, bitcoin as protocol,
    explorer::models::{AddressSummary, Snapshot},
    providers::{Error, Method, Providers, Source, Sourced},
};
use axum::{
    Json, Router,
    extract::State,
    routing::{get, post},
};
use bitcoin::{OutPoint, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::Duration;

type Body<T> = Result<Json<T>, axum::extract::rejection::JsonRejection>;
fn body<T>(input: Body<T>) -> Result<T, ToolError> {
    input.map(|Json(p)| p).map_err(|e| {
        ToolError(if e.status() == axum::http::StatusCode::PAYLOAD_TOO_LARGE {
            "input_too_large"
        } else {
            "invalid_input"
        })
    })
}
fn mainnet(value: &str) -> Result<(), ToolError> {
    if value == "mainnet" {
        Ok(())
    } else {
        Err(ToolError("unsupported_lookup_network"))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Network {
    network: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Balance {
    address: String,
    network: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UtxoInput {
    txid: String,
    vout: u32,
    network: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Broadcast {
    hex: String,
    network: String,
    #[serde(default)]
    confirmed: bool,
    reviewed_txid: Option<String>,
    reviewed_fee_sat: Option<String>,
}

#[derive(Deserialize)]
struct Script {
    hex: String,
}
#[derive(Deserialize)]
struct RpcUtxo {
    bestblock: String,
    confirmations: u32,
    value: serde_json::Number,
    #[serde(rename = "scriptPubKey")]
    script: Script,
    coinbase: bool,
}
impl RpcUtxo {
    fn valid(&self) -> bool {
        protocol::hash(&self.bestblock).is_some()
            && qbitcoin_tools_core::decimal(&self.value.to_string(), 8, protocol::MAX_MONEY_SAT)
                .is_ok()
            && qbitcoin_tools_core::unhex(&self.script.hex, 10_000).is_ok()
    }
    fn sats(&self) -> Result<u64, Error> {
        qbitcoin_tools_core::decimal(&self.value.to_string(), 8, protocol::MAX_MONEY_SAT)
            .map_err(|_| Error::InvalidResponse)
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Utxo {
    txid: String,
    vout: u32,
    unspent: bool,
    value_sat: Option<String>,
    confirmations: Option<u32>,
    coinbase: Option<bool>,
    best_block_hash: Option<String>,
}
async fn utxo(state: &AppState, id: &str, vout: u32) -> Result<Snapshot<Utxo>, Error> {
    let id = protocol::hash(id).ok_or(Error::InvalidInput)?;
    state
        .explorer
        .cached(format!("tool:utxo:{id}:{vout}"), 15, async {
            let reply = state
                .explorer
                .providers
                .rpc::<Option<RpcUtxo>, _>(Method::GetTxOut, json!([id, vout, true]), |v| {
                    v.as_ref().is_none_or(RpcUtxo::valid)
                })
                .await?;
            let data = match reply.value {
                Some(value) => Utxo {
                    txid: id.clone(),
                    vout,
                    unspent: true,
                    value_sat: Some(value.sats()?.to_string()),
                    confirmations: Some(value.confirmations),
                    coinbase: Some(value.coinbase),
                    best_block_hash: Some(value.bestblock),
                },
                None => Utxo {
                    txid: id.clone(),
                    vout,
                    unspent: false,
                    value_sat: None,
                    confirmations: None,
                    coinbase: None,
                    best_block_hash: None,
                },
            };
            Ok(Snapshot::new(reply.source, data))
        })
        .await
}

// Broadcast review deliberately bypasses the UTXO cache: fee input values must
// come from fresh outpoint lookups, not a possibly spent snapshot.
async fn input_value(
    providers: &Providers,
    outpoint: Option<&OutPoint>,
) -> Result<Option<Sourced<u64>>, Error> {
    let Some(outpoint) = outpoint else {
        return Ok(None);
    };
    let reply = providers
        .rpc::<Option<RpcUtxo>, _>(
            Method::GetTxOut,
            json!([outpoint.txid.to_string(), outpoint.vout, true]),
            |v| v.as_ref().is_none_or(RpcUtxo::valid),
        )
        .await?;
    Ok(Some(Sourced {
        value: reply.value.ok_or(Error::InvalidInput)?.sats()?,
        source: reply.source,
    }))
}
struct FeeReview {
    fee: u64,
    sources: Vec<Source>,
}
async fn review_fee(providers: &Providers, tx: &Transaction) -> Result<FeeReview, Error> {
    if tx.is_coinbase() || tx.input.len() > 10 || tx.output.len() > 25 {
        return Err(Error::InvalidInput);
    }
    let mut total = 0u64;
    let mut sources = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for input in &tx.input {
        if !seen.insert(input.previous_output) {
            return Err(Error::InvalidInput);
        }
    }
    for inputs in tx.input.chunks(3) {
        let (a, b, c) = tokio::join!(
            input_value(providers, inputs.first().map(|i| &i.previous_output)),
            input_value(providers, inputs.get(1).map(|i| &i.previous_output)),
            input_value(providers, inputs.get(2).map(|i| &i.previous_output))
        );
        for value in [a?, b?, c?].into_iter().flatten() {
            total = total
                .checked_add(value.value)
                .filter(|v| *v <= protocol::MAX_MONEY_SAT)
                .ok_or(Error::InvalidResponse)?;
            if !sources.contains(&value.source) {
                sources.push(value.source);
            }
        }
    }
    let output = tx.output.iter().map(|o| o.value.to_sat()).sum::<u64>();
    total
        .checked_sub(output)
        .map(|fee| FeeReview { fee, sources })
        .ok_or(Error::InvalidInput)
}

pub(super) fn check_review(
    confirmed: bool,
    txid: &str,
    fee: u64,
    reviewed_txid: Option<&str>,
    reviewed_fee: Option<&str>,
) -> Result<(), ToolError> {
    if confirmed && (reviewed_txid != Some(txid) || reviewed_fee != Some(fee.to_string().as_str()))
    {
        return Err(ToolError("broadcast_review_mismatch"));
    }
    Ok(())
}

async fn broadcast(
    State(state): State<AppState>,
    input: Body<Broadcast>,
) -> Result<Json<Value>, ResponseError> {
    let p = body(input)?;
    mainnet(&p.network)?;
    let hex = p.hex.clone();
    let tx = tokio::task::spawn_blocking(move || qbitcoin_tools_core::transaction(&hex))
        .await
        .map_err(|_| ToolError("calculation_unavailable"))?
        .map_err(ToolError)?;
    let txid = tx.compute_txid().to_string();
    let operation = async {
        let fee_review = review_fee(&state.explorer.providers, &tx).await?;
        let fee = fee_review.fee;
        check_review(
            p.confirmed,
            &txid,
            fee,
            p.reviewed_txid.as_deref(),
            p.reviewed_fee_sat.as_deref(),
        )?;
        if !p.confirmed {
            let hex = p.hex.clone();
            let mut review = tokio::task::spawn_blocking(move || {
                qbitcoin_tools_core::calculate(
                    "bitcoin-transaction-decoder",
                    json!({"hex":hex,"network":"mainnet"}),
                )
            })
            .await
            .map_err(|_| ToolError("calculation_unavailable"))?
            .map_err(ToolError)?;
            review["fee_sat"] = json!(fee.to_string());
            review["fee_sources"] = json!(fee_review.sources);
            review["updated_at"] = json!(crate::providers::now());
            review["broadcast"] = json!(false);
            review["confirmation_required"] = json!(true);
            return Ok(Json(review));
        }
        let reply = state
            .explorer
            .providers
            .rpc::<String, _>(Method::SendRawTransaction, json!([p.hex]), |id| id == &txid)
            .await?;
        Ok(Json(
            json!({"txid":reply.value,"network":"mainnet","source":reply.source,"broadcast":true}),
        ))
    };
    tokio::time::timeout(Duration::from_secs(25), operation)
        .await
        .map_err(|_| Error::Unavailable)?
}

pub(super) enum ResponseError {
    Tool(ToolError),
    Provider(Error),
}
impl From<ToolError> for ResponseError {
    fn from(e: ToolError) -> Self {
        Self::Tool(e)
    }
}
impl From<Error> for ResponseError {
    fn from(e: Error) -> Self {
        Self::Provider(e)
    }
}
impl axum::response::IntoResponse for ResponseError {
    fn into_response(self) -> axum::response::Response {
        match self {
            Self::Tool(e) => e.into_response(),
            Self::Provider(e) => e.into_response(),
        }
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/tools/bitcoin-balance-checker",post(|State(state):State<AppState>,input:Body<Balance>|async move {
            let p=body(input)?;mainnet(&p.network)?;
            let snapshot=tokio::time::timeout(Duration::from_secs(25),state.explorer.address(&p.address)).await.map_err(|_|Error::Unavailable)??;
            Ok::<Json<Snapshot<AddressSummary>>,ResponseError>(Json(snapshot))
        }))
        .route("/api/v1/tools/bitcoin-mempool",post(|State(state):State<AppState>,input:Body<Network>|async move {
            let p=body(input)?;mainnet(&p.network)?;
            let overview=tokio::time::timeout(Duration::from_secs(25),state.explorer.overview()).await.map_err(|_|Error::Unavailable)??;
            let mempool=overview.mempool.ok_or(Error::Unavailable)?;
            Ok::<_,ResponseError>(Json(json!({"mempool":mempool,"fees":overview.fees,"warnings":overview.warnings})))
        }))
        .route("/api/v1/tools/fees",get(|State(state):State<AppState>|async move {
            let overview=tokio::time::timeout(Duration::from_secs(25),state.explorer.overview()).await.map_err(|_|Error::Unavailable)??;
            Ok::<_,Error>(Json(overview.fees))
        }))
        .route("/api/v1/tools/bitcoin-utxo-checker",post(|State(state):State<AppState>,input:Body<UtxoInput>|async move {
            let p=body(input)?;mainnet(&p.network)?;
            let result=tokio::time::timeout(Duration::from_secs(25),utxo(&state,&p.txid,p.vout)).await.map_err(|_|Error::Unavailable)??;
            Ok::<_,ResponseError>(Json(result))
        }))
        .route("/api/v1/tools/bitcoin-transaction-broadcast",post(broadcast))
        .layer(axum::extract::DefaultBodyLimit::max(qbitcoin_tools_core::MAX_INPUT_BYTES))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::post;
    use bitcoin::{
        Amount, ScriptBuf, Sequence, TxIn, TxOut, Witness, absolute, hashes::Hash, transaction,
    };
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    async fn mock(result: Value) -> (Providers, tokio::task::JoinHandle<()>, Arc<AtomicUsize>) {
        let count = Arc::new(AtomicUsize::new(0));
        let requests = count.clone();
        let router = Router::new().route(
            "/",
            post(move |Json(request): Json<Value>| {
                let value = result.clone();
                let count = requests.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    assert!(matches!(
                        request["method"].as_str(),
                        Some("gettxout") | Some("sendrawtransaction")
                    ));
                    Json(json!({"id":request["id"],"result":value,"error":null}))
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });
        (Providers::mocked(&url), task, count)
    }
    fn tx() -> Transaction {
        Transaction {
            version: transaction::Version::TWO,
            lock_time: absolute::LockTime::ZERO,
            input: vec![TxIn {
                previous_output: OutPoint {
                    txid: bitcoin::Txid::from_byte_array([1; 32]),
                    vout: 0,
                },
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: vec![TxOut {
                value: Amount::from_sat(900),
                script_pubkey: ScriptBuf::new(),
            }],
        }
    }
    fn rpc_value() -> Value {
        let mut v:Value=serde_json::from_str(r#"{"confirmations":1,"value":0.00001000,"scriptPubKey":{"hex":"51"},"coinbase":false}"#).unwrap();
        v["bestblock"] = json!("ab".repeat(32));
        v
    }
    #[test]
    fn all_network_tools_require_mainnet_and_valid_typed_inputs() {
        for slug in [
            "bitcoin-mempool",
            "bitcoin-balance-checker",
            "bitcoin-utxo-checker",
            "bitcoin-transaction-broadcast",
        ] {
            assert!(mainnet("mainnet").is_ok(), "{slug}");
            for net in ["testnet", "signet", "regtest", "ethereum", ""] {
                assert!(mainnet(net).is_err(), "{slug}");
            }
        }
        assert!(
            serde_json::from_value::<UtxoInput>(json!({"txid":"a","vout":-1,"network":"mainnet"}))
                .is_err()
        );
        assert!(
            serde_json::from_value::<Balance>(
                json!({"address":"a","network":"mainnet","private_key":"sentinel"})
            )
            .is_err()
        );
        assert!(
            serde_json::from_value::<Network>(json!({"network":"mainnet","seed":"sentinel"}))
                .is_err()
        );
        assert!(
            serde_json::from_value::<Broadcast>(
                json!({"hex":"a","network":"mainnet","confirmed":"true"})
            )
            .is_err()
        );
    }
    #[test]
    fn unspent_values_are_exact_and_malformed_upstream_data_is_rejected() {
        let mut v: RpcUtxo = serde_json::from_value(rpc_value()).unwrap();
        assert!(v.valid());
        assert_eq!(v.sats(), Ok(1000));
        v.value = serde_json::from_str("0.00000001").unwrap();
        assert_eq!(v.sats(), Ok(1));
        v.value = serde_json::from_str("-1").unwrap();
        assert!(!v.valid());
        v.value = serde_json::from_str("21000001").unwrap();
        assert!(!v.valid());
        v.value = serde_json::from_str("1").unwrap();
        v.bestblock = "bad".into();
        assert!(!v.valid());
    }
    #[tokio::test]
    async fn fee_review_uses_fresh_inputs_and_rejects_double_spends_before_rpc() {
        let (providers, task, count) = mock(rpc_value()).await;
        let t = tx();
        let review = review_fee(&providers, &t).await.unwrap();
        assert_eq!(review.fee, 100);
        assert_eq!(review.sources, vec![Source::Publicnode]);
        let mut duplicate = t.clone();
        duplicate.input.push(t.input[0].clone());
        assert!(review_fee(&providers, &duplicate).await.is_err());
        assert_eq!(count.load(Ordering::SeqCst), 1);
        let mut overspend = t;
        overspend.output[0].value = Amount::from_sat(1001);
        assert!(review_fee(&providers, &overspend).await.is_err());
        task.abort();
    }
    #[tokio::test]
    async fn spent_or_unknown_outpoint_is_null_and_never_authorizes_broadcast() {
        let (providers, task, _) = mock(Value::Null).await;
        let reply = providers
            .rpc::<Option<RpcUtxo>, _>(Method::GetTxOut, json!(["ab".repeat(32), 0, true]), |v| {
                v.as_ref().is_none_or(RpcUtxo::valid)
            })
            .await
            .unwrap();
        assert!(reply.value.is_none());
        assert!(review_fee(&providers, &tx()).await.is_err());
        task.abort();
    }
    #[tokio::test]
    async fn submission_checks_the_returned_txid_against_the_review() {
        let id = "ab".repeat(32);
        let (providers, task, _) = mock(json!(id)).await;
        let reply = providers
            .rpc::<String, _>(
                Method::SendRawTransaction,
                json!(["fixture-signed-hex"]),
                |v| v == &id,
            )
            .await
            .unwrap();
        assert_eq!(reply.value, id);
        task.abort();
    }
}
