//! Bitcoin identifiers, network validation and exact transaction amounts.

use bitcoin::{Address, BlockHash, Network, Transaction, Txid, consensus::encode::deserialize_hex};
use std::str::FromStr;

pub const MAX_MONEY_SAT: u64 = 2_100_000_000_000_000;

pub fn hash(value: &str) -> Option<String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    BlockHash::from_str(value).ok().map(|hash| hash.to_string())
}

pub fn height(value: &str) -> Option<u32> {
    if value.is_empty() || value.len() > 10 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

pub fn address(value: &str) -> Option<Address> {
    if value.len() > 90 {
        return None;
    }
    Address::from_str(value)
        .ok()?
        .require_network(Network::Bitcoin)
        .ok()
}

pub fn transaction(hex: &str, expected_txid: &str) -> Option<Transaction> {
    if hex.len() > 8_000_000 {
        return None;
    }
    let tx: Transaction = deserialize_hex(hex).ok()?;
    if tx.compute_txid() != Txid::from_str(expected_txid).ok()?
        || tx.input.is_empty()
        || tx.output.is_empty()
        || tx.weight().to_wu() > 4_000_000
    {
        return None;
    }
    let total = tx
        .output
        .iter()
        .try_fold(0u64, |sum, output| sum.checked_add(output.value.to_sat()))?;
    (total <= MAX_MONEY_SAT).then_some(tx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::{blockdata::constants::genesis_block, consensus::encode::serialize_hex};

    #[test]
    fn identifiers_reject_ambiguous_or_unbounded_inputs() {
        assert_eq!(height("0"), Some(0));
        assert_eq!(height("4294967295"), Some(u32::MAX));
        for invalid in ["", "-1", "1.2", "1e3", " 42", "4294967296", "00000000000"] {
            assert_eq!(height(invalid), None);
        }
        assert_eq!(hash(&"AB".repeat(32)), Some("ab".repeat(32)));
        assert!(hash(&"0".repeat(63)).is_none());
        assert!(hash(&"z".repeat(64)).is_none());
    }

    #[test]
    fn address_checksum_and_mainnet_are_required() {
        assert!(address("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa").is_some());
        assert!(address("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNb").is_none());
        assert!(address("mipcBbFg9gMiCh81Kj8tqqdgoZub1ZJRfn").is_none());
        assert!(address("not-an-address").is_none());
    }

    #[test]
    fn canonical_genesis_transaction_is_verified_without_float_amounts() {
        let tx = &genesis_block(Network::Bitcoin).txdata[0];
        let hex = serialize_hex(tx);
        let decoded = transaction(&hex, &tx.compute_txid().to_string()).unwrap();
        assert!(decoded.is_coinbase());
        assert_eq!(decoded.output[0].value.to_sat(), 5_000_000_000);
        assert!(transaction(&hex, &"0".repeat(64)).is_none());
        assert!(transaction(&(hex + "00"), &tx.compute_txid().to_string()).is_none());
        assert!(transaction("malformed", &tx.compute_txid().to_string()).is_none());
    }
}
