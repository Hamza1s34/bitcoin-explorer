use bitcoin::{Psbt, consensus::encode::serialize_hex, secp256k1::Secp256k1};
use miniscript::psbt::PsbtExt;
use qbitcoin_tools_core::{Result, network, parse, transaction, unhex};
use serde::Deserialize;
use serde_json::{Value, json};
use std::str::FromStr;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Decode {
    psbt: String,
    network: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Combine {
    psbts: Vec<String>,
    network: String,
    finalize: bool,
}

fn decode(value: &str) -> Result<Psbt> {
    if value.len() > 500_000 {
        return Err("psbt_too_large");
    }
    let psbt = if value.starts_with("70736274ff") {
        Psbt::deserialize(&unhex(value, 250_000)?).map_err(|_| "invalid_psbt")?
    } else {
        Psbt::from_str(value).map_err(|_| "invalid_psbt")?
    };
    transaction(&serialize_hex(&psbt.unsigned_tx))?;
    Ok(psbt)
}
pub fn calculate(tool: &str, input: Value) -> Result<Value> {
    if tool == "psbt-decoder" {
        let p: Decode = parse(input)?;
        let net = network(&p.network)?;
        let psbt = decode(&p.psbt)?;
        let mut summary = qbitcoin_tools_core::calculate(
            "bitcoin-transaction-decoder",
            json!({"hex":serialize_hex(&psbt.unsigned_tx),"network":p.network}),
        )?;
        summary["partial_signature_counts"] = json!(
            psbt.inputs
                .iter()
                .take(25)
                .map(|i| i.partial_sigs.len())
                .collect::<Vec<_>>()
        );
        summary["finalized_inputs"] = json!(
            psbt.inputs
                .iter()
                .filter(|i| i.final_script_sig.is_some() || i.final_script_witness.is_some())
                .count()
        );
        summary["fee_sat"] = json!(psbt.fee().ok().map(|f| f.to_sat().to_string()));
        summary["network"] = json!(net.to_string());
        return Ok(summary);
    }
    let p: Combine = parse(input)?;
    network(&p.network)?;
    if p.psbts.is_empty() || p.psbts.len() > 5 {
        return Err("invalid_psbt_count");
    }
    let mut parts = p.psbts.iter();
    let mut psbt = decode(parts.next().ok_or("invalid_psbt_count")?)?;
    for value in parts {
        psbt.combine(decode(value)?)
            .map_err(|_| "incompatible_psbts")?;
    }
    if !p.finalize {
        return Ok(json!({"psbt":psbt.to_string(),"finalized":false,"broadcast":false}));
    }
    let secp = Secp256k1::verification_only();
    psbt.finalize_mut(&secp)
        .map_err(|_| "psbt_not_finalizable")?;
    // Miniscript extraction verifies final satisfaction; rust-bitcoin bounds the fee.
    let tx = psbt.extract(&secp).map_err(|_| "invalid_final_psbt")?;
    psbt.clone()
        .extract_tx()
        .map_err(|_| "unsafe_or_unknown_psbt_fee")?;
    Ok(
        json!({"psbt":psbt.to_string(),"hex":serialize_hex(&tx),"txid":tx.compute_txid().to_string(),"finalized":true,"broadcast":false}),
    )
}
