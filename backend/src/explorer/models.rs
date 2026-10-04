use crate::{
    bitcoin as protocol,
    providers::{Error, Source, now},
};
use bitcoin::{Address, Network, Transaction};
use serde::{Deserialize, Serialize, de};

// Decimal strings keep satoshi amounts exact in JavaScript, including lifetime totals.
mod satoshis {
    use serde::{Deserialize, Deserializer, Serializer, de};
    use std::{fmt::Display, str::FromStr};
    pub fn serialize<T: Display, S: Serializer>(
        value: &T,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&value.to_string())
    }
    pub fn deserialize<'de, T: FromStr, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<T, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(|_| de::Error::custom("invalid satoshi amount"))
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Snapshot<T> {
    pub network: String,
    pub source: Source,
    pub updated_at: u64,
    pub data: T,
}
impl<T> Snapshot<T> {
    pub fn new(source: Source, data: T) -> Self {
        Self {
            network: "mainnet".into(),
            source,
            updated_at: now(),
            data,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ChainInfo {
    pub height: u32,
    pub best_block_hash: String,
    pub difficulty: f64,
}
#[derive(Deserialize)]
pub struct RpcChain {
    pub chain: String,
    pub blocks: u32,
    pub bestblockhash: String,
    pub difficulty: f64,
    pub initialblockdownload: bool,
}
impl RpcChain {
    pub fn valid(&self) -> bool {
        self.chain == "main"
            && !self.initialblockdownload
            && protocol::hash(&self.bestblockhash).is_some()
            && self.difficulty.is_finite()
            && self.difficulty > 0.0
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Overview {
    pub chain: Snapshot<ChainInfo>,
    pub mempool: Option<Snapshot<Mempool>>,
    pub fees: Vec<Snapshot<FeeEstimate>>,
    pub blocks: Vec<Snapshot<BlockSummary>>,
    pub warnings: Vec<String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Mempool {
    pub transactions: u64,
    pub vbytes: u64,
}
#[derive(Deserialize)]
pub struct RpcMempool {
    pub loaded: bool,
    pub size: u64,
    pub bytes: u64,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct FeeEstimate {
    pub requested_blocks: u16,
    pub estimated_blocks: u16,
    pub sat_vb: Option<f64>,
}
#[derive(Deserialize)]
pub struct RpcFee {
    pub feerate: Option<f64>,
    pub blocks: u16,
}
impl RpcFee {
    pub fn valid(&self) -> bool {
        (2..=1008).contains(&self.blocks)
            && self
                .feerate
                .is_none_or(|fee| fee.is_finite() && (0.0..=21_000_000.0).contains(&fee))
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct BlockSummary {
    pub hash: String,
    pub height: u32,
    pub time: u64,
    pub transactions: u32,
}
#[derive(Deserialize)]
pub struct RpcStats {
    pub blockhash: String,
    pub height: u32,
    pub time: u64,
    pub txs: u32,
}
impl RpcStats {
    pub fn valid(&self, height: u32) -> bool {
        self.height == height
            && protocol::hash(&self.blockhash).is_some()
            && self.time > 0
            && (1..=100_000).contains(&self.txs)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct RpcHeader {
    pub hash: String,
    pub height: u32,
    pub confirmations: i64,
    pub time: u64,
    pub difficulty: f64,
    pub merkleroot: String,
    pub previousblockhash: Option<String>,
    pub nextblockhash: Option<String>,
}
impl RpcHeader {
    pub fn valid(&self, expected: &str) -> bool {
        self.hash == expected
            && self.confirmations >= -1
            && self.time > 0
            && self.difficulty.is_finite()
            && self.difficulty > 0.0
            && protocol::hash(&self.merkleroot).is_some()
            && self
                .previousblockhash
                .as_ref()
                .is_none_or(|hash| protocol::hash(hash).is_some())
            && self
                .nextblockhash
                .as_ref()
                .is_none_or(|hash| protocol::hash(hash).is_some())
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct RpcBlock {
    #[serde(flatten)]
    pub header: RpcHeader,
    pub size: u32,
    pub weight: u32,
    #[serde(rename = "nTx")]
    pub transaction_count: u32,
    pub tx: Vec<String>,
}
impl RpcBlock {
    pub fn valid(&self, expected: &str) -> bool {
        self.header.valid(expected)
            && self.size <= 4_000_000
            && self.size >= 80
            && self.weight <= 4_000_000
            && self.weight >= self.size
            && self.tx.len() == self.transaction_count as usize
            && !self.tx.is_empty()
            && self.tx.len() <= 100_000
            && self.tx.iter().all(|hash| protocol::hash(hash).is_some())
    }
}
#[derive(Serialize)]
pub struct BlockPage {
    pub header: RpcHeader,
    pub size: u32,
    pub weight: u32,
    pub transaction_count: u32,
    pub txids: Vec<String>,
    pub offset: usize,
    pub next_offset: Option<usize>,
}

#[derive(Deserialize)]
struct RawTransaction {
    txid: String,
    hex: String,
    blockhash: Option<String>,
    confirmations: Option<i64>,
    blocktime: Option<u64>,
    in_active_chain: Option<bool>,
}
pub struct RpcTransaction {
    pub tx: Transaction,
    pub block_hash: Option<String>,
    pub confirmations: i64,
    pub block_time: Option<u64>,
}
impl<'de> Deserialize<'de> for RpcTransaction {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawTransaction::deserialize(deserializer)?;
        let tx = protocol::transaction(&raw.hex, &raw.txid)
            .ok_or_else(|| de::Error::custom("invalid transaction"))?;
        if raw
            .blockhash
            .as_ref()
            .is_some_and(|hash| protocol::hash(hash).is_none())
            || raw.confirmations.is_some_and(|count| count < -1)
            || raw.confirmations.is_some_and(|count| count > 0) && raw.blockhash.is_none()
        {
            return Err(de::Error::custom("invalid transaction metadata"));
        }
        Ok(Self {
            tx,
            block_hash: raw.blockhash,
            confirmations: if raw.in_active_chain == Some(false) {
                -1
            } else {
                raw.confirmations.unwrap_or(0)
            },
            block_time: raw.blocktime,
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Input {
    pub txid: Option<String>,
    pub vout: Option<u32>,
    pub sequence: u32,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Output {
    pub index: usize,
    #[serde(with = "satoshis")]
    pub value_sat: u64,
    pub address: Option<String>,
    pub kind: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct TransactionData {
    pub txid: String,
    pub block_hash: Option<String>,
    pub confirmations: i64,
    pub block_time: Option<u64>,
    pub size: usize,
    pub vsize: usize,
    pub weight: u64,
    pub coinbase: bool,
    pub signals_rbf: bool,
    #[serde(with = "satoshis")]
    pub total_output_sat: u64,
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
}
impl From<RpcTransaction> for TransactionData {
    fn from(raw: RpcTransaction) -> Self {
        let tx = raw.tx;
        let outputs: Vec<_> = tx
            .output
            .iter()
            .enumerate()
            .map(|(index, output)| {
                let address = Address::from_script(&output.script_pubkey, Network::Bitcoin).ok();
                Output {
                    index,
                    value_sat: output.value.to_sat(),
                    kind: address
                        .as_ref()
                        .and_then(Address::address_type)
                        .map(|kind| kind.to_string())
                        .unwrap_or_else(|| {
                            if output.script_pubkey.is_op_return() {
                                "op_return".into()
                            } else {
                                "script".into()
                            }
                        }),
                    address: address.map(|address| address.to_string()),
                }
            })
            .collect();
        Self {
            txid: tx.compute_txid().to_string(),
            block_hash: raw.block_hash,
            confirmations: raw.confirmations,
            block_time: raw.block_time,
            size: tx.total_size(),
            vsize: tx.vsize(),
            weight: tx.weight().to_wu(),
            coinbase: tx.is_coinbase(),
            signals_rbf: !tx.is_coinbase() && tx.input.iter().any(|input| input.sequence.is_rbf()),
            total_output_sat: outputs.iter().map(|output| output.value_sat).sum(),
            inputs: tx
                .input
                .iter()
                .map(|input| Input {
                    txid: (!input.previous_output.is_null())
                        .then(|| input.previous_output.txid.to_string()),
                    vout: (!input.previous_output.is_null()).then_some(input.previous_output.vout),
                    sequence: input.sequence.to_consensus_u32(),
                })
                .collect(),
            outputs,
        }
    }
}
#[derive(Serialize)]
pub struct TransactionPage {
    #[serde(flatten)]
    pub transaction: TransactionData,
    pub input_count: usize,
    pub output_count: usize,
    pub input_offset: usize,
    pub output_offset: usize,
    pub next_input_offset: Option<usize>,
    pub next_output_offset: Option<usize>,
}

#[derive(Deserialize)]
pub struct AddressStats {
    pub funded_txo_count: u64,
    pub funded_txo_sum: u64,
    pub spent_txo_count: u64,
    pub spent_txo_sum: u64,
    pub tx_count: u64,
}
#[derive(Deserialize)]
pub struct IndexedAddress {
    pub address: String,
    pub chain_stats: AddressStats,
    pub mempool_stats: AddressStats,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct AddressSummary {
    pub address: String,
    pub address_type: String,
    #[serde(with = "satoshis")]
    pub confirmed_balance_sat: u64,
    #[serde(with = "satoshis")]
    pub unconfirmed_delta_sat: i64,
    #[serde(with = "satoshis")]
    pub total_received_sat: u64,
    #[serde(with = "satoshis")]
    pub total_sent_sat: u64,
    pub confirmed_transactions: u64,
    pub unconfirmed_transactions: u64,
    pub confirmed_utxos: u64,
}
impl IndexedAddress {
    pub fn summary(&self, expected: &str) -> Result<AddressSummary, Error> {
        let parsed = protocol::address(&self.address).ok_or(Error::InvalidResponse)?;
        if parsed.to_string() != expected {
            return Err(Error::InvalidResponse);
        }
        let chain = &self.chain_stats;
        let mempool = &self.mempool_stats;
        let balance = chain
            .funded_txo_sum
            .checked_sub(chain.spent_txo_sum)
            .filter(|balance| *balance <= protocol::MAX_MONEY_SAT)
            .ok_or(Error::InvalidResponse)?;
        let unconfirmed = i64::try_from(mempool.funded_txo_sum)
            .map_err(|_| Error::InvalidResponse)?
            .checked_sub(i64::try_from(mempool.spent_txo_sum).map_err(|_| Error::InvalidResponse)?)
            .ok_or(Error::InvalidResponse)?;
        if unconfirmed.unsigned_abs() > protocol::MAX_MONEY_SAT {
            return Err(Error::InvalidResponse);
        }
        Ok(AddressSummary {
            address: expected.into(),
            address_type: parsed
                .address_type()
                .map(|kind| kind.to_string())
                .unwrap_or_else(|| "unknown".into()),
            confirmed_balance_sat: balance,
            unconfirmed_delta_sat: unconfirmed,
            total_received_sat: chain.funded_txo_sum,
            total_sent_sat: chain.spent_txo_sum,
            confirmed_transactions: chain.tx_count,
            unconfirmed_transactions: mempool.tx_count,
            confirmed_utxos: chain
                .funded_txo_count
                .checked_sub(chain.spent_txo_count)
                .ok_or(Error::InvalidResponse)?,
        })
    }
}

#[derive(Deserialize)]
pub struct IndexedStatus {
    pub confirmed: bool,
    pub block_height: Option<u32>,
    pub block_hash: Option<String>,
    pub block_time: Option<u64>,
}
#[derive(Deserialize)]
pub struct IndexedOutput {
    pub value: u64,
    pub scriptpubkey_address: Option<String>,
}
#[derive(Deserialize)]
pub struct IndexedInput {
    pub prevout: Option<IndexedOutput>,
}
#[derive(Deserialize)]
pub struct IndexedTransaction {
    pub txid: String,
    pub fee: u64,
    pub weight: u64,
    pub status: IndexedStatus,
    pub vin: Vec<IndexedInput>,
    pub vout: Vec<IndexedOutput>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct AddressTransaction {
    pub txid: String,
    pub block_height: u32,
    pub block_hash: String,
    pub block_time: u64,
    #[serde(with = "satoshis")]
    pub fee_sat: u64,
    pub vsize: u64,
    #[serde(with = "satoshis")]
    pub value_change_sat: i64,
}
impl IndexedTransaction {
    pub fn summary(&self, address: &str) -> Result<AddressTransaction, Error> {
        let status = &self.status;
        if protocol::hash(&self.txid).is_none()
            || !status.confirmed
            || self.weight == 0
            || self.weight > 4_000_000
            || self.fee > protocol::MAX_MONEY_SAT
            || self.vin.is_empty()
            || self.vout.is_empty()
            || self.vin.len() > 100_000
            || self.vout.len() > 100_000
        {
            return Err(Error::InvalidResponse);
        }
        let mut received = 0u64;
        let mut spent = 0u64;
        for output in &self.vout {
            if output.value > protocol::MAX_MONEY_SAT {
                return Err(Error::InvalidResponse);
            }
            if output.scriptpubkey_address.as_deref() == Some(address) {
                received = received
                    .checked_add(output.value)
                    .ok_or(Error::InvalidResponse)?;
            }
        }
        for input in &self.vin {
            if let Some(prevout) = &input.prevout {
                if prevout.value > protocol::MAX_MONEY_SAT {
                    return Err(Error::InvalidResponse);
                }
                if prevout.scriptpubkey_address.as_deref() == Some(address) {
                    spent = spent
                        .checked_add(prevout.value)
                        .ok_or(Error::InvalidResponse)?;
                }
            }
        }
        let delta = i64::try_from(received)
            .map_err(|_| Error::InvalidResponse)?
            .checked_sub(i64::try_from(spent).map_err(|_| Error::InvalidResponse)?)
            .ok_or(Error::InvalidResponse)?;
        Ok(AddressTransaction {
            txid: self.txid.clone(),
            block_height: status.block_height.ok_or(Error::InvalidResponse)?,
            block_hash: status
                .block_hash
                .as_ref()
                .filter(|hash| protocol::hash(hash).is_some())
                .ok_or(Error::InvalidResponse)?
                .clone(),
            block_time: status
                .block_time
                .filter(|time| *time > 0)
                .ok_or(Error::InvalidResponse)?,
            fee_sat: self.fee,
            vsize: self.weight.div_ceil(4),
            value_change_sat: delta,
        })
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct AddressHistory {
    pub address: String,
    pub transactions: Vec<AddressTransaction>,
    pub next_cursor: Option<String>,
}

pub fn page_slice<T: Clone>(items: &[T], offset: usize) -> Result<(Vec<T>, Option<usize>), Error> {
    if !offset.is_multiple_of(25) || offset > items.len() {
        return Err(Error::InvalidInput);
    }
    let end = offset.saturating_add(25).min(items.len());
    Ok((
        items[offset..end].to_vec(),
        (end < items.len()).then_some(end),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pagination_is_bounded_and_does_not_skip_or_repeat_entries() {
        let values: Vec<_> = (0..51).collect();
        assert_eq!(
            page_slice(&values, 0).unwrap(),
            ((0..25).collect(), Some(25))
        );
        assert_eq!(
            page_slice(&values, 25).unwrap(),
            ((25..50).collect(), Some(50))
        );
        assert_eq!(page_slice(&values, 50).unwrap(), (vec![50], None));
        assert_eq!(page_slice::<u8>(&[], 0).unwrap(), (vec![], None));
        assert!(page_slice(&values, 1).is_err());
        assert!(page_slice(&values, 75).is_err());
    }

    #[test]
    fn address_amounts_are_exact_and_unconfirmed_spends_can_be_negative() {
        let address = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
        let mut raw: IndexedAddress = serde_json::from_value(json!({"address":address,"chain_stats":{"funded_txo_count":2,"funded_txo_sum":100000001,"spent_txo_count":1,"spent_txo_sum":1,"tx_count":3},"mempool_stats":{"funded_txo_count":0,"funded_txo_sum":0,"spent_txo_count":1,"spent_txo_sum":123,"tx_count":1}})).unwrap();
        let summary = raw.summary(address).unwrap();
        assert_eq!(summary.confirmed_balance_sat, 100000000);
        assert_eq!(summary.unconfirmed_delta_sat, -123);
        assert_eq!(summary.confirmed_utxos, 1);
        assert!(raw.summary("another-address").is_err());
        raw.chain_stats.spent_txo_sum = u64::MAX;
        assert!(raw.summary(address).is_err());
    }

    #[test]
    fn address_history_rejects_invalid_status_and_keeps_exact_value_changes() {
        let address = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
        let mut raw: IndexedTransaction = serde_json::from_value(json!({"txid":"ab".repeat(32),"fee":127,"weight":401,"status":{"confirmed":true,"block_height":1,"block_hash":"cd".repeat(32),"block_time":123},"vin":[{"prevout":{"value":2000,"scriptpubkey_address":address}}],"vout":[{"value":1001,"scriptpubkey_address":address}]})).unwrap();
        let summary = raw.summary(address).unwrap();
        assert_eq!(summary.value_change_sat, -999);
        assert_eq!(summary.vsize, 101);
        raw.status.confirmed = false;
        assert!(raw.summary(address).is_err());
        raw.status.confirmed = true;
        raw.vout[0].value = u64::MAX;
        assert!(raw.summary(address).is_err());
    }

    #[test]
    fn fee_estimates_accept_unavailable_estimates_but_not_negative_rates() {
        assert!(
            RpcFee {
                feerate: None,
                blocks: 6
            }
            .valid()
        );
        assert!(
            RpcFee {
                feerate: Some(0.00001),
                blocks: 2
            }
            .valid()
        );
        assert!(
            !RpcFee {
                feerate: Some(-1.0),
                blocks: 6
            }
            .valid()
        );
        assert!(
            !RpcFee {
                feerate: Some(f64::NAN),
                blocks: 6
            }
            .valid()
        );
        assert!(
            !RpcFee {
                feerate: None,
                blocks: 0
            }
            .valid()
        );
    }
}
