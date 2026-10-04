//! Local-only wallet tools. This crate must never be linked into the HTTP API.

mod keys;
mod psbt;

use bip39::{Language, Mnemonic};
use bitcoin::base64::{Engine as _, engine::general_purpose::STANDARD};
use bitcoin::{
    PrivateKey,
    hashes::Hash,
    secp256k1::{Message, Secp256k1},
    sign_message::{MessageSignature, signed_msg_hash},
};
use qbitcoin_tools_core::{Result, address, hex, network, parse, unhex};
use qrcode::{Color, EcLevel, QrCode};
use serde::Deserialize;
use serde_json::{Value, json};
use zeroize::Zeroizing;

pub const LOCAL_TOOLS: &[&str] = &[
    "bitcoin-wallet-generator",
    "ethereum-wallet-generator",
    "litecoin-wallet-generator",
    "dogecoin-wallet-generator",
    "multi-coin-wallet-generator",
    "bip39-seed-phrase-generator",
    "bip39-seed-phrase-validator",
    "mnemonic-to-seed",
    "hd-wallet-derivation",
    "bitcoin-address-generator",
    "private-key-to-address",
    "wif-converter",
    "xpub-xprv-decoder",
    "bitcoin-paper-wallet-generator",
    "brain-wallet-generator",
    "psbt-decoder",
    "psbt-combine-finalize",
    "bitcoin-message-sign-verify",
    "bitcoin-qr-code-generator",
    "base58check-decoder",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Words {
    words: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Phrase {
    mnemonic: String,
    #[serde(default)]
    passphrase: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Base58 {
    operation: String,
    value: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MessageInput {
    operation: String,
    network: String,
    message: String,
    wif: Option<String>,
    address: Option<String>,
    signature: Option<String>,
}

pub fn mnemonic(words: usize) -> Result<Mnemonic> {
    let bytes = match words {
        12 => 16,
        15 => 20,
        18 => 24,
        21 => 28,
        24 => 32,
        _ => return Err("invalid_word_count"),
    };
    let mut entropy = Zeroizing::new(vec![0; bytes]);
    getrandom::fill(&mut entropy).map_err(|_| "secure_random_unavailable")?;
    Mnemonic::from_entropy_in(Language::English, &entropy).map_err(|_| "invalid_entropy")
}

pub fn phrase(value: &str) -> Result<Mnemonic> {
    if value.len() > 1024 {
        return Err("invalid_mnemonic");
    }
    Mnemonic::parse_in(Language::English, value).map_err(|_| "invalid_mnemonic")
}

pub fn calculate(tool: &str, input: Value) -> Result<Value> {
    if qbitcoin_tools_core::PUBLIC_TOOLS.contains(&tool) || tool == "btc-to-satoshi" {
        return qbitcoin_tools_core::calculate(tool, input);
    }
    match tool {
        "bitcoin-wallet-generator"
        | "ethereum-wallet-generator"
        | "litecoin-wallet-generator"
        | "dogecoin-wallet-generator"
        | "multi-coin-wallet-generator"
        | "bitcoin-paper-wallet-generator" => keys::wallet(tool, input),
        "bip39-seed-phrase-generator" => {
            let p: Words = parse(input)?;
            Ok(
                json!({"mnemonic":mnemonic(p.words)?.to_string(),"words":p.words,"language":"english","secret":true}),
            )
        }
        "bip39-seed-phrase-validator" | "mnemonic-to-seed" => {
            let p: Phrase = parse(input)?;
            let text = Zeroizing::new(p.mnemonic);
            let passphrase = Zeroizing::new(p.passphrase);
            if passphrase.len() > 256 {
                return Err("passphrase_too_long");
            }
            let m = phrase(&text)?;
            if tool == "bip39-seed-phrase-validator" {
                return Ok(
                    json!({"valid":true,"words":m.word_count(),"language":"english","safe_to_use_not_proven":true}),
                );
            }
            let seed = Zeroizing::new(m.to_seed(passphrase.as_str()));
            Ok(json!({"seed_hex":hex(&*seed),"secret":true}))
        }
        "hd-wallet-derivation" => keys::derive(input),
        "bitcoin-address-generator" | "private-key-to-address" => keys::key_address(tool, input),
        "wif-converter" => keys::wif(input),
        "xpub-xprv-decoder" => keys::extended(input),
        "brain-wallet-generator" => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Empty {}
            let _: Empty = parse(input)?;
            Ok(
                json!({"educational_only":true,"warning":"Human-chosen phrases are unsafe for real funds. Use a securely generated mnemonic instead.","key_generation_available":false}),
            )
        }
        "base58check-decoder" => {
            let p: Base58 = parse(input)?;
            let value = Zeroizing::new(p.value);
            match p.operation.as_str() {
                "decode" => {
                    if value.len() > 350 {
                        return Err("input_too_large");
                    }
                    let decoded = Zeroizing::new(
                        bitcoin::base58::decode_check(&value).map_err(|_| "invalid_base58check")?,
                    );
                    Ok(
                        json!({"payload_hex":hex(&decoded),"bytes":decoded.len(),"checksum_valid":true,"may_contain_secret":true}),
                    )
                }
                "encode" => {
                    let decoded = Zeroizing::new(unhex(&value, 256)?);
                    if decoded.is_empty() {
                        return Err("empty_payload");
                    }
                    Ok(
                        json!({"base58check":bitcoin::base58::encode_check(&decoded),"may_contain_secret":true}),
                    )
                }
                _ => Err("invalid_operation"),
            }
        }
        "psbt-decoder" | "psbt-combine-finalize" => psbt::calculate(tool, input),
        "bitcoin-message-sign-verify" => message(input),
        "bitcoin-qr-code-generator" => {
            let payment = qbitcoin_tools_core::calculate("bitcoin-uri-generator", input)?;
            let uri = payment["uri"].as_str().ok_or("invalid_payment")?;
            let qr = QrCode::with_error_correction_level(uri.as_bytes(), EcLevel::M)
                .map_err(|_| "payment_too_large")?;
            let rows: Vec<String> = qr
                .to_colors()
                .chunks(qr.width())
                .map(|row| {
                    row.iter()
                        .map(|c| if *c == Color::Dark { '1' } else { '0' })
                        .collect()
                })
                .collect();
            Ok(
                json!({"uri":uri,"network":payment["network"],"width":qr.width(),"rows":rows,"quiet_zone_modules":4}),
            )
        }
        _ => Err("unsupported_tool"),
    }
}

fn message(input: Value) -> Result<Value> {
    let p: MessageInput = parse(input)?;
    let net = network(&p.network)?;
    if p.message.len() > 10_000 {
        return Err("message_too_large");
    }
    let secp = Secp256k1::new();
    let hash = signed_msg_hash(&p.message);
    match p.operation.as_str() {
        "sign" => {
            let wif = Zeroizing::new(p.wif.ok_or("missing_wif")?);
            let key = PrivateKey::from_wif(&wif).map_err(|_| "invalid_wif")?;
            if key.network != net.into() {
                return Err("key_network_mismatch");
            }
            let signature = MessageSignature::new(
                secp.sign_ecdsa_recoverable(
                    &Message::from_digest(hash.to_byte_array()),
                    &key.inner,
                ),
                key.compressed,
            );
            let addr = bitcoin::Address::p2pkh(key.public_key(&secp), net);
            Ok(
                json!({"scheme":"bitcoin_legacy_p2pkh","address":addr.to_string(),"signature":signature.to_base64(),"network":p.network}),
            )
        }
        "verify" => {
            let addr = address(&p.address.ok_or("missing_address")?, net)?;
            let encoded = p.signature.ok_or("missing_signature")?;
            if encoded.len() != 88 {
                return Err("invalid_signature");
            }
            let bytes = STANDARD.decode(&encoded).map_err(|_| "invalid_signature")?;
            if bytes.len() != 65 || !(27..=34).contains(&bytes[0]) {
                return Err("invalid_signature");
            }
            let sig = MessageSignature::from_base64(&encoded).map_err(|_| "invalid_signature")?;
            let valid = sig
                .is_signed_by_address(&secp, &addr, hash)
                .map_err(|_| "unsupported_message_address_type")?;
            Ok(json!({"valid":valid,"scheme":"bitcoin_legacy_p2pkh","network":p.network}))
        }
        _ => Err("invalid_operation"),
    }
}

/// JSON is only an in-memory WASM boundary, never a network request.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn run_tool(tool: &str, input: String) -> std::result::Result<String, wasm_bindgen::JsValue> {
    let input = Zeroizing::new(input);
    if input.len() > qbitcoin_tools_core::MAX_INPUT_BYTES {
        return Err(wasm_bindgen::JsValue::from_str("input_too_large"));
    }
    let value: Value = serde_json::from_str(&input)
        .map_err(|_| wasm_bindgen::JsValue::from_str("invalid_input"))?;
    calculate(tool, value)
        .and_then(|v| serde_json::to_string(&v).map_err(|_| "serialization_failed"))
        .map_err(wasm_bindgen::JsValue::from_str)
}
