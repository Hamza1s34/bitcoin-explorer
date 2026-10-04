//! Bounded, deterministic public calculations shared by the API and local WASM.
//! There is deliberately no key generation, signing or secret input in this crate.

use bitcoin::{Address, Network, ScriptBuf, Transaction, consensus::encode::deserialize_hex};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::str::FromStr;

pub type Result<T> = std::result::Result<T, &'static str>;
pub const MAX_MONEY: u64 = 2_100_000_000_000_000;
pub const MAX_INPUT_BYTES: usize = 2_100_000;

pub fn parse<T: DeserializeOwned>(input: Value) -> Result<T> {
    serde_json::from_value(input).map_err(|_| "invalid_input")
}

pub fn network(value: &str) -> Result<Network> {
    match value {
        "mainnet" => Ok(Network::Bitcoin),
        "testnet" => Ok(Network::Testnet),
        "signet" => Ok(Network::Signet),
        "regtest" => Ok(Network::Regtest),
        _ => Err("unsupported_network"),
    }
}

pub fn address(value: &str, net: Network) -> Result<Address> {
    if value.len() > 90 {
        return Err("invalid_address");
    }
    Address::from_str(value)
        .map_err(|_| "invalid_address")?
        .require_network(net)
        .map_err(|_| "address_network_mismatch")
}

pub fn integer(value: &str, max: u64) -> Result<u64> {
    if value.is_empty() || value.len() > 20 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid_integer");
    }
    value
        .parse::<u64>()
        .ok()
        .filter(|v| *v <= max)
        .ok_or("amount_out_of_range")
}

/// Parse a nonnegative decimal into fixed units. Never round user input.
pub fn decimal(value: &str, places: u32, max: u64) -> Result<u64> {
    if value.is_empty() || value.len() > 40 {
        return Err("invalid_decimal");
    }
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    if whole.is_empty()
        || (value.contains('.') && fraction.is_empty())
        || fraction.len() > places as usize
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("invalid_decimal");
    }
    let scale = 10u64.checked_pow(places).ok_or("invalid_precision")?;
    let whole = integer(whole, max)?;
    let fraction = if fraction.is_empty() {
        0
    } else {
        integer(fraction, max)?
            .checked_mul(10u64.pow(places - fraction.len() as u32))
            .ok_or("amount_out_of_range")?
    };
    whole
        .checked_mul(scale)
        .and_then(|v| v.checked_add(fraction))
        .filter(|v| *v <= max)
        .ok_or("amount_out_of_range")
}

pub fn btc(sat: u64) -> String {
    format!("{}.{:08}", sat / 100_000_000, sat % 100_000_000)
}

fn fee(size: u64, rate: &str) -> Result<u64> {
    if size == 0 || size > 1_000_000 {
        return Err("invalid_vsize");
    }
    let rate = decimal(rate, 3, 1_000_000_000)?;
    let value = (u128::from(size) * u128::from(rate)).div_ceil(1000);
    u64::try_from(value)
        .ok()
        .filter(|v| *v <= MAX_MONEY)
        .ok_or("amount_out_of_range")
}

pub fn transaction(hex: &str) -> Result<Transaction> {
    if hex.len() > 2_000_000 || hex.is_empty() {
        return Err("invalid_transaction");
    }
    let tx: Transaction = deserialize_hex(hex).map_err(|_| "invalid_transaction")?;
    if tx.input.is_empty() || tx.output.is_empty() || tx.weight().to_wu() > 4_000_000 {
        return Err("invalid_transaction");
    }
    tx.output
        .iter()
        .try_fold(0u64, |sum, out| sum.checked_add(out.value.to_sat()))
        .filter(|v| *v <= MAX_MONEY)
        .ok_or("invalid_transaction_amount")?;
    Ok(tx)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Convert {
    value: String,
    unit: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fee {
    vsize: u64,
    rate_sat_vb: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rbf {
    original_fee_sat: String,
    original_vsize: u64,
    replacement_vsize: u64,
    target_rate_sat_vb: String,
    incremental_rate_sat_vb: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cpfp {
    parent_fee_sat: String,
    parent_vsize: u64,
    child_vsize: u64,
    target_rate_sat_vb: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Height {
    height: u32,
    network: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reward {
    height: u32,
    network: String,
    fees_sat: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddressInput {
    address: String,
    network: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bech32 {
    network: String,
    #[serde(default = "decode_operation")]
    operation: String,
    address: Option<String>,
    version: Option<u8>,
    program_hex: Option<String>,
}
fn decode_operation() -> String {
    "decode".into()
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Uri {
    address: String,
    network: String,
    amount_btc: Option<String>,
    label: Option<String>,
    message: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tx {
    hex: String,
    network: String,
    #[serde(default)]
    offset: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Script {
    hex: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Price {
    btc: String,
    price_per_btc: String,
    currency: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Confirmation {
    target_blocks: u16,
}

pub const PUBLIC_TOOLS: &[&str] = &[
    "btc-satoshi-converter",
    "bitcoin-fee-estimator",
    "rbf-calculator",
    "cpfp-calculator",
    "bitcoin-halving-countdown",
    "bitcoin-difficulty-adjustment",
    "bitcoin-block-reward-calculator",
    "bitcoin-address-validator",
    "bitcoin-uri-generator",
    "bech32-decoder",
    "bitcoin-script-decoder",
    "bitcoin-txid-calculator",
    "bitcoin-transaction-decoder",
    "bitcoin-transaction-size-calculator",
    "bitcoin-price-calculator",
    "bitcoin-confirmation-estimator",
];

pub fn calculate(tool: &str, input: Value) -> Result<Value> {
    match tool {
        "btc-satoshi-converter" | "btc-to-satoshi" => {
            let p: Convert = parse(input)?;
            let sat = match p.unit.as_str() {
                "btc" => decimal(&p.value, 8, MAX_MONEY)?,
                "satoshi" => integer(&p.value, MAX_MONEY)?,
                _ => return Err("invalid_unit"),
            };
            Ok(json!({"satoshi":sat.to_string(),"btc":btc(sat)}))
        }
        "bitcoin-fee-estimator" => {
            let p: Fee = parse(input)?;
            Ok(
                json!({"fee_sat":fee(p.vsize, &p.rate_sat_vb)?.to_string(),"vsize":p.vsize,"rate_sat_vb":p.rate_sat_vb,"estimate":true}),
            )
        }
        "rbf-calculator" => {
            let p: Rbf = parse(input)?;
            let old = integer(&p.original_fee_sat, MAX_MONEY)?;
            fee(p.original_vsize, "0")?;
            let target = fee(p.replacement_vsize, &p.target_rate_sat_vb)?;
            let increment = fee(p.replacement_vsize, &p.incremental_rate_sat_vb)?;
            let relay = old.checked_add(increment).ok_or("amount_out_of_range")?;
            // Strictly improve the original transaction's feerate, even if size changes.
            let higher_rate = (u128::from(old) * u128::from(p.replacement_vsize))
                / u128::from(p.original_vsize)
                + 1;
            let required = u128::from(target.max(relay)).max(higher_rate);
            if required > u128::from(MAX_MONEY) {
                return Err("amount_out_of_range");
            }
            Ok(
                json!({"replacement_fee_sat":required.to_string(),"additional_fee_sat":(required-u128::from(old)).to_string(),"estimate":true,"assumption":"single_conflict_no_descendants","policy_acceptance_guaranteed":false}),
            )
        }
        "cpfp-calculator" => {
            let p: Cpfp = parse(input)?;
            let parent = integer(&p.parent_fee_sat, MAX_MONEY)?;
            fee(p.parent_vsize, "0")?;
            fee(p.child_vsize, "0")?;
            let package = p
                .parent_vsize
                .checked_add(p.child_vsize)
                .filter(|s| *s <= 1_000_000)
                .ok_or("invalid_vsize")?;
            let total = fee(package, &p.target_rate_sat_vb)?;
            let child = total.saturating_sub(parent);
            Ok(
                json!({"child_fee_sat":child.to_string(),"package_fee_sat":(parent+child).to_string(),"package_vsize":package,"estimate":true,"child_relay_fee_included":false,"policy_acceptance_guaranteed":false}),
            )
        }
        "bitcoin-halving-countdown" | "bitcoin-difficulty-adjustment" => {
            let p: Height = parse(input)?;
            let net = network(&p.network)?;
            if tool == "bitcoin-difficulty-adjustment" && net == Network::Regtest {
                return Err("regtest_retarget_disabled");
            }
            let interval: u64 = if tool == "bitcoin-halving-countdown" {
                if net == Network::Regtest {
                    150
                } else {
                    210_000
                }
            } else {
                2016
            };
            let next = (u64::from(p.height) / interval + 1) * interval;
            let remaining = next - u64::from(p.height);
            Ok(
                json!({"network":p.network,"height":p.height,"next_height":next,"remaining_blocks":remaining,"target_spacing_seconds":600,"estimated_seconds":remaining*600,"estimate":true}),
            )
        }
        "bitcoin-block-reward-calculator" => {
            let p: Reward = parse(input)?;
            let interval = if network(&p.network)? == Network::Regtest {
                150
            } else {
                210_000
            };
            let halves = p.height / interval;
            let subsidy = 5_000_000_000u64.checked_shr(halves).unwrap_or(0);
            let fees = integer(&p.fees_sat, MAX_MONEY)?;
            let reward = subsidy
                .checked_add(fees)
                .filter(|v| *v <= MAX_MONEY)
                .ok_or("amount_out_of_range")?;
            Ok(
                json!({"network":p.network,"subsidy_sat":subsidy.to_string(),"fees_sat":fees.to_string(),"reward_sat":reward.to_string(),"halvings":halves}),
            )
        }
        "bech32-decoder" => {
            let p: Bech32 = parse(input)?;
            let net = network(&p.network)?;
            let a = match p.operation.as_str() {
                "decode" => address(&p.address.ok_or("missing_address")?, net)?,
                "encode" => {
                    let version = bitcoin::WitnessVersion::try_from(
                        p.version.ok_or("missing_witness_version")?,
                    )
                    .map_err(|_| "invalid_witness_version")?;
                    let program = unhex(&p.program_hex.ok_or("missing_witness_program")?, 40)?;
                    let witness = bitcoin::WitnessProgram::new(version, &program)
                        .map_err(|_| "invalid_witness_program")?;
                    Address::from_witness_program(witness, net)
                }
                _ => return Err("invalid_operation"),
            };
            let witness = a.witness_program().ok_or("not_a_witness_address")?;
            Ok(
                json!({"valid":true,"address":a.to_string(),"network":p.network,"witness_version":witness.version().to_num(),"witness_program":hex(witness.program().as_bytes()),"encoding":if witness.version().to_num()==0 {"bech32"}else{"bech32m"}}),
            )
        }
        "bitcoin-address-validator" => {
            let p: AddressInput = parse(input)?;
            let a = address(&p.address, network(&p.network)?)?;
            let witness = a.witness_program();
            Ok(
                json!({"valid":true,"address":a.to_string(),"network":p.network,"type":a.address_type().map(|t|t.to_string()),"script_pubkey":a.script_pubkey().to_hex_string(),"witness_version":witness.map(|w|w.version().to_num()),"witness_program":witness.map(|w|hex(w.program().as_bytes())),"encoding":witness.map(|w|if w.version().to_num()==0 {"bech32"} else {"bech32m"})}),
            )
        }
        "bitcoin-uri-generator" => {
            let p: Uri = parse(input)?;
            let a = address(&p.address, network(&p.network)?)?;
            let mut params = Vec::new();
            if let Some(amount) = p.amount_btc.filter(|s| !s.is_empty()) {
                params.push(format!("amount={}", btc(decimal(&amount, 8, MAX_MONEY)?)));
            }
            for (key, value) in [("label", p.label), ("message", p.message)] {
                if let Some(value) = value.filter(|s| !s.is_empty()) {
                    if value.len() > 256 || value.chars().any(char::is_control) {
                        return Err("invalid_payment_text");
                    }
                    params.push(format!("{key}={}", percent(&value)));
                }
            }
            let uri = format!(
                "bitcoin:{a}{}{}",
                if params.is_empty() { "" } else { "?" },
                params.join("&")
            );
            Ok(json!({"uri":uri,"network":p.network}))
        }
        "bitcoin-script-decoder" => {
            let p: Script = parse(input)?;
            let script = ScriptBuf::from_bytes(unhex(&p.hex, 10_000)?);
            if script.instructions().any(|i| i.is_err()) {
                return Err("invalid_script");
            }
            Ok(
                json!({"asm":script.to_asm_string(),"bytes":script.len(),"consensus_validated":false}),
            )
        }
        "bitcoin-txid-calculator"
        | "bitcoin-transaction-decoder"
        | "bitcoin-transaction-size-calculator" => {
            let p: Tx = parse(input)?;
            let net = network(&p.network)?;
            let tx = transaction(&p.hex)?;
            if !p.offset.is_multiple_of(25) || p.offset > tx.input.len().max(tx.output.len()) {
                return Err("invalid_offset");
            }
            let mut result = json!({"txid":tx.compute_txid().to_string(),"wtxid":tx.compute_wtxid().to_string(),"bytes":tx.total_size(),"weight":tx.weight().to_wu(),"vsize":tx.vsize(),"network":p.network,"network_inferred_from_hex":false,"consensus_validated":false});
            if tool == "bitcoin-transaction-decoder" {
                result["version"] = json!(tx.version.0);
                result["lock_time"] = json!(tx.lock_time.to_consensus_u32());
                result["input_count"] = json!(tx.input.len());
                result["output_count"] = json!(tx.output.len());
                result["coinbase"] = json!(tx.is_coinbase());
                result["signals_rbf"] =
                    json!(!tx.is_coinbase() && tx.input.iter().any(|i| i.sequence.is_rbf()));
                result["inputs"] = json!(tx.input.iter().skip(p.offset).take(25).map(|i|json!({"txid":i.previous_output.txid.to_string(),"vout":i.previous_output.vout,"sequence":i.sequence.to_consensus_u32()})).collect::<Vec<_>>());
                result["outputs"] = json!(tx.output.iter().enumerate().skip(p.offset).take(25).map(|(index,o)|json!({"index":index,"value_sat":o.value.to_sat().to_string(),"address":Address::from_script(&o.script_pubkey,net).ok().map(|a|a.to_string()),"script_pubkey":o.script_pubkey.to_hex_string()})).collect::<Vec<_>>());
                result["offset"] = json!(p.offset);
                result["next_offset"] = json!(
                    (p.offset + 25 < tx.input.len().max(tx.output.len())).then_some(p.offset + 25)
                );
            }
            Ok(result)
        }
        "bitcoin-price-calculator" => {
            let p: Price = parse(input)?;
            if p.currency.len() != 3 || !p.currency.bytes().all(|b| b.is_ascii_uppercase()) {
                return Err("invalid_currency");
            }
            let sats = decimal(&p.btc, 8, MAX_MONEY)?;
            let cents = decimal(&p.price_per_btc, 2, 1_000_000_000_000)?;
            let value = (u128::from(sats) * u128::from(cents) + 50_000_000) / 100_000_000;
            Ok(
                json!({"currency":p.currency,"minor_units":value.to_string(),"value":format!("{}.{:02}",value/100,value%100),"source":"user_supplied_price","decimal_places":2,"rounding":"half_up","estimate":true}),
            )
        }
        "bitcoin-confirmation-estimator" => {
            let p: Confirmation = parse(input)?;
            if !(1..=1008).contains(&p.target_blocks) {
                return Err("invalid_confirmation_target");
            }
            Ok(
                json!({"target_blocks":p.target_blocks,"expected_seconds":u64::from(p.target_blocks)*600,"basis":"600_second_target_spacing","estimate":true,"mempool_inclusion_guaranteed":false}),
            )
        }
        _ => Err("unsupported_tool"),
    }
}

#[cfg(all(target_arch = "wasm32", feature = "wasm"))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn run_tool(tool: &str, input: &str) -> std::result::Result<String, wasm_bindgen::JsValue> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(wasm_bindgen::JsValue::from_str("input_too_large"));
    }
    let value = serde_json::from_str(input)
        .map_err(|_| wasm_bindgen::JsValue::from_str("invalid_input"))?;
    calculate(tool, value)
        .and_then(|v| serde_json::to_string(&v).map_err(|_| "serialization_failed"))
        .map_err(wasm_bindgen::JsValue::from_str)
}

pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(result, "{byte:02x}").expect("writing to String");
    }
    result
}

pub fn unhex(value: &str, max: usize) -> Result<Vec<u8>> {
    use bitcoin::hex::FromHex;
    if value.len() > max * 2 || !value.len().is_multiple_of(2) {
        return Err("invalid_hex");
    }
    Vec::from_hex(value).map_err(|_| "invalid_hex")
}

fn percent(value: &str) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            write!(out, "%{b:02X}").expect("writing to String");
        }
    }
    out
}
