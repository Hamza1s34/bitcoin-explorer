use bitcoin::{
    Address, CompressedPublicKey, Network, PrivateKey, PublicKey,
    bip32::{ChildNumber, DerivationPath, Xpriv, Xpub},
    hashes::{Hash, hash160},
    secp256k1::{Secp256k1, SecretKey},
};
use qbitcoin_tools_core::{Result, hex, network, parse, unhex};
use serde::Deserialize;
use serde_json::{Value, json};
use sha3::{Digest, Keccak256};
use std::str::FromStr;
use zeroize::Zeroizing;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wallet {
    network: String,
    words: usize,
    address_type: String,
    coin: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyInput {
    network: String,
    address_type: String,
    private_key_hex: Option<String>,
    public_key: Option<String>,
    #[serde(default = "yes")]
    compressed: bool,
}
fn yes() -> bool {
    true
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wif {
    operation: String,
    network: String,
    value: String,
    #[serde(default = "yes")]
    compressed: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Extended {
    key: String,
    network: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Derive {
    seed_hex: String,
    path: String,
    network: String,
    address_type: String,
    count: u32,
}

fn secret(value: &str) -> Result<SecretKey> {
    let bytes = Zeroizing::new(unhex(value, 32)?);
    SecretKey::from_slice(&bytes).map_err(|_| "invalid_private_key")
}

pub fn btc_address(key: PublicKey, net: Network, kind: &str) -> Result<Address> {
    if kind == "p2pkh" {
        return Ok(Address::p2pkh(key, net));
    }
    let compressed =
        CompressedPublicKey::try_from(key).map_err(|_| "segwit_requires_compressed_key")?;
    match kind {
        "p2wpkh" => Ok(Address::p2wpkh(&compressed, net)),
        "p2sh-p2wpkh" => Ok(Address::p2shwpkh(&compressed, net)),
        "p2tr" => Ok(Address::p2tr(
            &Secp256k1::verification_only(),
            key.inner.x_only_public_key().0,
            None,
            net,
        )),
        _ => Err("unsupported_address_type"),
    }
}

pub fn ethereum_address(key: PublicKey) -> String {
    let bytes = key.inner.serialize_uncompressed();
    let hash = Keccak256::digest(&bytes[1..]);
    checksum_eth(&hex(&hash[12..]))
}
fn checksum_eth(lower: &str) -> String {
    let digest = hex(&Keccak256::digest(lower.as_bytes()));
    let mut result = String::from("0x");
    for (c, h) in lower.chars().zip(digest.bytes()) {
        result.push(if h >= b'8' { c.to_ascii_uppercase() } else { c });
    }
    result
}

pub fn wallet(tool: &str, input: Value) -> Result<Value> {
    let p: Wallet = parse(input)?;
    if tool == "multi-coin-wallet-generator" && p.network != "mainnet" {
        return Err("only_mainnet_supported_for_this_coin");
    }
    let coin = match tool {
        "ethereum-wallet-generator" => "ethereum",
        "litecoin-wallet-generator" => "litecoin",
        "dogecoin-wallet-generator" => "dogecoin",
        "multi-coin-wallet-generator" => p.coin.as_deref().ok_or("missing_coin")?,
        _ => "bitcoin",
    };
    if coin != "bitcoin" && p.network != "mainnet" {
        return Err("only_mainnet_supported_for_this_coin");
    }
    let net = network(&p.network)?;
    let (purpose, coin_type) = match coin {
        "bitcoin" => (
            match p.address_type.as_str() {
                "p2pkh" => 44,
                "p2sh-p2wpkh" => 49,
                "p2wpkh" => 84,
                "p2tr" => 86,
                _ => return Err("unsupported_address_type"),
            },
            if net == Network::Bitcoin { 0 } else { 1 },
        ),
        "ethereum" => (44, 60),
        "litecoin" => (44, 2),
        "dogecoin" => (44, 3),
        _ => return Err("unsupported_coin"),
    };
    if coin != "bitcoin" && p.address_type != "p2pkh" {
        return Err("unsupported_address_type_for_coin");
    }
    let mnemonic = crate::mnemonic(p.words)?;
    let seed = Zeroizing::new(mnemonic.to_seed(""));
    let path = format!("m/{purpose}'/{coin_type}'/0'/0/0");
    let secp = Secp256k1::new();
    let master = Xpriv::new_master(net, &*seed).map_err(|_| "invalid_seed")?;
    let child = master
        .derive_priv(
            &secp,
            &DerivationPath::from_str(&path).map_err(|_| "invalid_path")?,
        )
        .map_err(|_| "derivation_failed")?;
    let private = child.to_priv();
    let public = private.public_key(&secp);
    let address = match coin {
        "bitcoin" => btc_address(public, net, &p.address_type)?.to_string(),
        "ethereum" => ethereum_address(public),
        "litecoin" | "dogecoin" => {
            let mut addr = vec![if coin == "litecoin" { 48 } else { 30 }];
            addr.extend_from_slice(&hash160::Hash::hash(&public.to_bytes()).to_byte_array());
            bitcoin::base58::encode_check(&addr)
        }
        _ => return Err("unsupported_coin"),
    };
    let mut result = json!({"coin":coin,"network":p.network,"address_type":if coin=="ethereum" {"eip55"}else{&p.address_type},"address":address,"mnemonic":mnemonic.to_string(),"path":path,"secret":true,"backup_required":true});
    if tool == "bitcoin-paper-wallet-generator" {
        result["wif"] = json!(private.to_wif());
        result["warning"] = json!(
            "Paper wallets and printers can expose keys. Do not use without an independent security review."
        );
    }
    Ok(result)
}

pub fn key_address(tool: &str, input: Value) -> Result<Value> {
    let p: KeyInput = parse(input)?;
    let net = network(&p.network)?;
    let public = if tool == "private-key-to-address" {
        let text = Zeroizing::new(p.private_key_hex.ok_or("missing_private_key")?);
        let key = PrivateKey {
            compressed: p.compressed,
            network: net.into(),
            inner: secret(&text)?,
        };
        key.public_key(&Secp256k1::new())
    } else {
        let text = p.public_key.ok_or("missing_public_key")?;
        if text.len() > 130 {
            return Err("invalid_public_key");
        }
        PublicKey::from_str(&text).map_err(|_| "invalid_public_key")?
    };
    Ok(
        json!({"address":btc_address(public,net,&p.address_type)?.to_string(),"public_key":public.to_string(),"network":p.network,"address_type":p.address_type}),
    )
}

pub fn wif(input: Value) -> Result<Value> {
    let p: Wif = parse(input)?;
    let net = network(&p.network)?;
    let value = Zeroizing::new(p.value);
    match p.operation.as_str() {
        "encode" => {
            let key = PrivateKey {
                compressed: p.compressed,
                network: net.into(),
                inner: secret(&value)?,
            };
            Ok(
                json!({"wif":key.to_wif(),"network":p.network,"compressed":p.compressed,"secret":true}),
            )
        }
        "decode" => {
            if value.len() > 52 {
                return Err("invalid_wif");
            }
            let key = PrivateKey::from_wif(&value).map_err(|_| "invalid_wif")?;
            if key.network != net.into() {
                return Err("key_network_mismatch");
            }
            Ok(
                json!({"private_key_hex":hex(&key.inner.secret_bytes()),"network":p.network,"compressed":key.compressed,"secret":true}),
            )
        }
        _ => Err("invalid_operation"),
    }
}

pub fn extended(input: Value) -> Result<Value> {
    let p: Extended = parse(input)?;
    let net = network(&p.network)?;
    let key = Zeroizing::new(p.key);
    if key.len() > 112 {
        return Err("invalid_extended_key");
    }
    let (key, private) = if let Ok(key) = Xpriv::from_str(&key) {
        (Xpub::from_priv(&Secp256k1::new(), &key), true)
    } else {
        (
            Xpub::from_str(&key).map_err(|_| "invalid_extended_key")?,
            false,
        )
    };
    if key.network != net.into() {
        return Err("key_network_mismatch");
    }
    Ok(
        json!({"network":p.network,"depth":key.depth,"parent_fingerprint":key.parent_fingerprint.to_string(),"child_number":key.child_number.to_string(),"public_key":key.public_key.to_string(),"xpub":key.to_string(),"input_was_private":private,"privacy_sensitive":true}),
    )
}

pub fn derive(input: Value) -> Result<Value> {
    let p: Derive = parse(input)?;
    let net = network(&p.network)?;
    if p.count == 0 || p.count > 20 || p.path.len() > 160 || !p.path.starts_with("m/") {
        return Err("invalid_derivation_request");
    }
    let path = DerivationPath::from_str(&p.path).map_err(|_| "invalid_path")?;
    if path.len() > 10 {
        return Err("invalid_path");
    }
    let text = Zeroizing::new(p.seed_hex);
    let seed = Zeroizing::new(unhex(&text, 64)?);
    if seed.len() < 16 {
        return Err("invalid_seed_length");
    }
    let secp = Secp256k1::new();
    let master = Xpriv::new_master(net, &seed).map_err(|_| "invalid_seed")?;
    let parent = master
        .derive_priv(&secp, &path)
        .map_err(|_| "derivation_failed")?;
    let mut addresses = Vec::new();
    for index in 0..p.count {
        let child = parent
            .derive_priv(
                &secp,
                &[ChildNumber::from_normal_idx(index).map_err(|_| "invalid_path")?],
            )
            .map_err(|_| "derivation_failed")?;
        addresses.push(json!({"path":format!("{}/{index}",p.path),"address":btc_address(child.to_priv().public_key(&secp),net,&p.address_type)?.to_string()}));
    }
    Ok(
        json!({"network":p.network,"parent_path":p.path,"xpub":Xpub::from_priv(&secp,&parent).to_string(),"addresses":addresses,"privacy_sensitive":true}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ethereum_checksum_matches_erc55_vectors() {
        // https://eips.ethereum.org/EIPS/eip-55#test-cases
        for expected in [
            "0x52908400098527886E0F7030069857D2E4169EE7",
            "0x8617E340B3D01FA5F11F306F4090FD50E238070D",
            "0xde709f2102306220921060314715629080e2fb77",
            "0x27b1fdb04752bbc536007a920d24acb045561c26",
            "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
            "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
            "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
            "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
        ] {
            assert_eq!(checksum_eth(&expected[2..].to_ascii_lowercase()), expected);
        }
    }
}
