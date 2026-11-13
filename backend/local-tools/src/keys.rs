use bitcoin::{
    Address, CompressedPublicKey, Network, PrivateKey, PublicKey,
    bip32::{ChildNumber, DerivationPath, Xpriv, Xpub},
    hashes::{
        Hash, HashEngine, hash160,
        hmac::{Hmac, HmacEngine},
        ripemd160, sha256, sha512,
    },
    secp256k1::{Secp256k1, SecretKey},
};
use ed25519_dalek::SigningKey;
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
    coins: Option<Vec<String>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BrainWallet {
    phrase: String,
    hash_algorithm: String,
    network: String,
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
    checksum_eth(&hex(&evm_account(key)))
}
fn evm_account(key: PublicKey) -> [u8; 20] {
    let bytes = key.inner.serialize_uncompressed();
    let hash = Keccak256::digest(&bytes[1..]);
    let mut account = [0; 20];
    account.copy_from_slice(&hash[12..]);
    account
}
fn tron_address(key: PublicKey) -> String {
    let mut payload = [0x41; 21];
    payload[1..].copy_from_slice(&evm_account(key));
    bitcoin::base58::encode_check(&payload)
}
fn cosmos_address(key: PublicKey) -> Result<String> {
    bitcoin::bech32::encode::<bitcoin::bech32::Bech32>(
        bitcoin::bech32::Hrp::parse("cosmos").map_err(|_| "invalid_address_prefix")?,
        &hash160::Hash::hash(&key.inner.serialize()).to_byte_array(),
    )
    .map_err(|_| "address_encoding_failed")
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
    let multi = tool == "multi-coin-wallet-generator";
    if multi && p.network != "mainnet" {
        return Err("only_mainnet_supported_for_this_coin");
    }
    let coins: Vec<&str> = if multi {
        match (&p.coin, &p.coins) {
            (Some(_), Some(_)) => return Err("ambiguous_coin_selection"),
            (None, Some(coins)) if coins.is_empty() || coins.len() > 7 => {
                return Err("invalid_coin_selection");
            }
            (None, Some(coins)) => coins.iter().map(String::as_str).collect(),
            (Some(coin), None) => vec![coin.as_str()],
            (None, None) => return Err("missing_coin"),
        }
    } else {
        if p.coins.is_some() {
            return Err("unsupported_coin_selection");
        }
        vec![match tool {
            "ethereum-wallet-generator" => "ethereum",
            "litecoin-wallet-generator" => "litecoin",
            "dogecoin-wallet-generator" => "dogecoin",
            _ => "bitcoin",
        }]
    };
    if coins.iter().any(|coin| *coin != "bitcoin") && p.network != "mainnet" {
        return Err("only_mainnet_supported_for_this_coin");
    }
    let net = network(&p.network)?;
    if p.coins.is_some() && p.address_type != "p2pkh" {
        return Err("unsupported_address_type_for_coin");
    }
    let mut paths = Vec::with_capacity(coins.len());
    for (index, coin) in coins.iter().enumerate() {
        if coins[..index].contains(coin) {
            return Err("duplicate_coin");
        }
        paths.push(wallet_path(coin, net, &p.address_type)?);
    }
    let mnemonic = crate::mnemonic(p.words)?;
    let seed = Zeroizing::new(mnemonic.to_seed(""));
    let secp = Secp256k1::new();
    let master = Xpriv::new_master(net, &*seed).map_err(|_| "invalid_seed")?;
    let mut wallets = Vec::with_capacity(coins.len());
    for (coin, path) in coins.into_iter().zip(paths) {
        let mut result = json!({"coin":coin,"network":p.network,"path":path});
        let parsed_path = DerivationPath::from_str(&path).map_err(|_| "invalid_path")?;
        let (address, kind) = if coin == "solana" {
            let node = ed25519_derive(&*seed, &parsed_path)?;
            let mut key = Zeroizing::new([0; 32]);
            key.copy_from_slice(&node[..32]);
            let public = SigningKey::from_bytes(&key).verifying_key().to_bytes();
            (bitcoin::base58::encode(&public), "base58-ed25519")
        } else {
            let child = master
                .derive_priv(&secp, &parsed_path)
                .map_err(|_| "derivation_failed")?;
            let private = child.to_priv();
            let public = private.public_key(&secp);
            if tool == "bitcoin-paper-wallet-generator" {
                result["wif"] = json!(private.to_wif());
                result["warning"] = json!(
                    "Paper wallets and printers can expose keys. Do not use without an independent security review."
                );
            }
            match coin {
                "ethereum" => (ethereum_address(public), "eip55"),
                "tron" => (tron_address(public), "base58check"),
                "cosmos" => (cosmos_address(public)?, "bech32"),
                "litecoin" | "dogecoin" => {
                    let mut payload = vec![if coin == "litecoin" { 48 } else { 30 }];
                    payload.extend_from_slice(
                        &hash160::Hash::hash(&public.to_bytes()).to_byte_array(),
                    );
                    (bitcoin::base58::encode_check(&payload), "p2pkh")
                }
                _ => (
                    btc_address(public, net, &p.address_type)?.to_string(),
                    p.address_type.as_str(),
                ),
            }
        };
        result["address"] = json!(address);
        result["address_type"] = json!(kind);
        wallets.push(result);
    }
    if p.coins.is_some() {
        return Ok(
            json!({"network":p.network,"mnemonic":mnemonic.to_string(),"wallets":wallets,"secret":true,"backup_required":true}),
        );
    }
    let mut result = wallets.remove(0);
    result["mnemonic"] = json!(mnemonic.to_string());
    result["secret"] = json!(true);
    result["backup_required"] = json!(true);
    Ok(result)
}

fn wallet_path(coin: &str, net: Network, kind: &str) -> Result<String> {
    let (purpose, coin_type) = match coin {
        "bitcoin" => (
            match kind {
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
        "tron" => (44, 195),
        "cosmos" => (44, 118),
        "solana" => (44, 501),
        _ => return Err("unsupported_coin"),
    };
    if coin != "bitcoin" && kind != "p2pkh" {
        return Err("unsupported_address_type_for_coin");
    }
    Ok(if coin == "solana" {
        format!("m/{purpose}'/{coin_type}'/0'/0'")
    } else {
        format!("m/{purpose}'/{coin_type}'/0'/0/0")
    })
}

// SLIP-0010 Ed25519 supports hardened children only. Hashing uses rust-bitcoin.
fn ed25519_derive(seed: &[u8], path: &DerivationPath) -> Result<Zeroizing<[u8; 64]>> {
    if !(16..=64).contains(&seed.len()) {
        return Err("invalid_seed");
    }
    if path.len() > 8 || path.into_iter().any(|child| !child.is_hardened()) {
        return Err("invalid_ed25519_path");
    }
    let mut engine = HmacEngine::<sha512::Hash>::new(b"ed25519 seed");
    engine.input(seed);
    let mut node = Zeroizing::new(Hmac::<sha512::Hash>::from_engine(engine).to_byte_array());
    for child in path {
        let mut data = Zeroizing::new([0; 37]);
        data[1..33].copy_from_slice(&node[..32]);
        data[33..].copy_from_slice(&u32::from(*child).to_be_bytes());
        let mut engine = HmacEngine::<sha512::Hash>::new(&node[32..]);
        engine.input(&*data);
        *node = Hmac::<sha512::Hash>::from_engine(engine).to_byte_array();
    }
    Ok(node)
}

pub fn brain_wallet(input: Value) -> Result<Value> {
    let p: BrainWallet = parse(input)?;
    let phrase = Zeroizing::new(p.phrase);
    if phrase.is_empty() || phrase.len() > 1024 {
        return Err("invalid_phrase_length");
    }
    let net = network(&p.network)?;
    let digest = Zeroizing::new(match p.hash_algorithm.as_str() {
        "sha256" => sha256::Hash::hash(phrase.as_bytes()).to_byte_array(),
        "ripemd160-sha256" => {
            let inner = Zeroizing::new(ripemd160::Hash::hash(phrase.as_bytes()).to_byte_array());
            sha256::Hash::hash(&*inner).to_byte_array()
        }
        _ => return Err("unsupported_hash_algorithm"),
    });
    let key = SecretKey::from_slice(&*digest).map_err(|_| "invalid_private_key")?;
    let secp = Secp256k1::new();
    let compressed = PrivateKey::new(key, net);
    let uncompressed = PrivateKey::new_uncompressed(key, net);
    let variant = |private: PrivateKey| {
        let public = private.public_key(&secp);
        json!({"wif":private.to_wif(),"public_key_hex":hex(&public.to_bytes()),"address":Address::p2pkh(public,net).to_string()})
    };
    Ok(
        json!({"network":p.network,"hash_algorithm":p.hash_algorithm,"private_key_hex":hex(&*digest),"compressed":variant(compressed),"uncompressed":variant(uncompressed),"secret":true,"warning":"Brain wallets are unsafe for real funds. Human-chosen phrases can be guessed; neither hash option makes them safe."}),
    )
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
    fn slip10_ed25519_matches_published_private_chain_and_public_vectors() {
        // https://github.com/satoshilabs/slips/blob/master/slip-0010.md
        let seed = unhex("000102030405060708090a0b0c0d0e0f", 64).unwrap();
        for (path, private, chain, public) in [
            (
                "m",
                "2b4be7f19ee27bbf30c667b642d5f4aa69fd169872f8fc3059c08ebae2eb19e7",
                "90046a93de5380a72b5e45010748567d5ea02bbf6522f979e05c0d8d8ca9fffb",
                "a4b2856bfec510abab89753fac1ac0e1112364e7d250545963f135f2a33188ed",
            ),
            (
                "m/0'",
                "68e0fe46dfb67e368c75379acec591dad19df3cde26e63b93a8e704f1dade7a3",
                "8b59aa11380b624e81507a27fedda59fea6d0b779a778918a2fd3590e16e9c69",
                "8c8a13df77a28f3445213a0f432fde644acaa215fc72dcdf300d5efaa85d350c",
            ),
            (
                "m/0'/1'",
                "b1d0bad404bf35da785a64ca1ac54b2617211d2777696fbffaf208f746ae84f2",
                "a320425f77d1b5c2505a6b1b27382b37368ee640e3557c315416801243552f14",
                "1932a5270f335bed617d5b935c80aedb1a35bd9fc1e31acafd5372c30f5c1187",
            ),
            (
                "m/0'/1'/2'",
                "92a5b23c0b8a99e37d07df3fb9966917f5d06e02ddbd909c7e184371463e9fc9",
                "2e69929e00b5ab250f49c3fb1c12f252de4fed2c1db88387094a0f8c4c9ccd6c",
                "ae98736566d30ed0e9d2f4486a64bc95740d89c7db33f52121f8ea8f76ff0fc1",
            ),
            (
                "m/0'/1'/2'/2'",
                "30d1dc7e5fc04c31219ab25a27ae00b50f6fd66622f6e9c913253d6511d1e662",
                "8f6d87f93d750e0efccda017d662a1b31a266e4a6f5993b15f5c1f07f74dd5cc",
                "8abae2d66361c879b900d204ad2cc4984fa2aa344dd7ddc46007329ac76c429c",
            ),
            (
                "m/0'/1'/2'/2'/1000000000'",
                "8f94d394a8e8fd6b1bc2f3f49f5c47e385281d5c17e65324b0f62483e37e8793",
                "68789923a0cac2cd5a29172a475fe9e0fb14cd6adb5ad98a3fa70333e7afa230",
                "3c24da049451555d51a7014a37337aa4e12d41e485abccfa46b47dfb2af54b7a",
            ),
        ] {
            let node = ed25519_derive(&seed, &DerivationPath::from_str(path).unwrap()).unwrap();
            assert_eq!(hex(&node[..32]), private);
            assert_eq!(hex(&node[32..]), chain);
            let key: [u8; 32] = node[..32].try_into().unwrap();
            assert_eq!(
                hex(&SigningKey::from_bytes(&key).verifying_key().to_bytes()),
                public
            );
        }
        for path in ["m/0", "m/0'/1", "m/0'/0'/0'/0'/0'/0'/0'/0'/0'"] {
            assert!(ed25519_derive(&seed, &DerivationPath::from_str(path).unwrap()).is_err());
        }
        for length in [15, 65] {
            assert!(ed25519_derive(&vec![0; length], &DerivationPath::default()).is_err());
        }
    }

    #[test]
    fn ed25519_public_key_matches_rfc8032_vector() {
        // https://www.rfc-editor.org/rfc/rfc8032#section-7.1
        let key: [u8; 32] = unhex(
            "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
            32,
        )
        .unwrap()
        .try_into()
        .unwrap();
        assert_eq!(
            hex(&SigningKey::from_bytes(&key).verifying_key().to_bytes()),
            "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
        );
    }

    #[test]
    fn tron_and_cosmos_addresses_match_independent_wallet_core_vectors() {
        // https://github.com/trustwallet/wallet-core/tree/master/tests/chains
        let secp = Secp256k1::new();
        for (key, expected) in [
            (
                "2d8f68944bdbfbc0769542fba8fc2d2a3de67393334471624364c7006da2aa54",
                "TJRyWwFs9wTFGZg3JbrVriFbNfCug5tDeC",
            ),
            (
                "be88df1d0bf30a923cb39c3bb953178baaf3726e8d3ce81e7c8462e046e0d835",
                "THRF3GuPnvvPzKoaT8pJex5XHmo8NNbCb3",
            ),
        ] {
            assert_eq!(
                tron_address(
                    PrivateKey::new(secret(key).unwrap(), Network::Bitcoin).public_key(&secp)
                ),
                expected
            );
        }
        let public = PublicKey::from_str(
            "0257286ec3f37d33557bbbaa000b27744ac9023aa9967cae75a181d1ff91fa9dc5",
        )
        .unwrap();
        assert_eq!(
            cosmos_address(public).unwrap(),
            "cosmos1hsk6jryyqjfhp5dhc55tc9jtckygx0eph6dd02"
        );
    }

    #[test]
    fn all_selected_coin_addresses_recover_from_the_shared_mnemonic() {
        let selected = [
            ("bitcoin", "m/44'/0'/0'/0/0"),
            ("ethereum", "m/44'/60'/0'/0/0"),
            ("solana", "m/44'/501'/0'/0'"),
            ("litecoin", "m/44'/2'/0'/0/0"),
            ("dogecoin", "m/44'/3'/0'/0/0"),
            ("tron", "m/44'/195'/0'/0/0"),
            ("cosmos", "m/44'/118'/0'/0/0"),
        ];
        let result = wallet("multi-coin-wallet-generator", json!({"coins":selected.map(|(coin,_)|coin),"network":"mainnet","words":12,"address_type":"p2pkh"})).unwrap();
        let mnemonic = crate::phrase(result["mnemonic"].as_str().unwrap()).unwrap();
        let seed = Zeroizing::new(mnemonic.to_seed(""));
        let secp = Secp256k1::new();
        let master = Xpriv::new_master(Network::Bitcoin, &*seed).unwrap();
        let wallets = result["wallets"].as_array().unwrap();
        assert_eq!(wallets.len(), 7);
        for (item, (coin, path)) in wallets.iter().zip(selected) {
            assert_eq!(item["coin"], coin);
            assert_eq!(item["network"], "mainnet");
            assert_eq!(item["path"], path);
            let path = DerivationPath::from_str(path).unwrap();
            let expected = if coin == "solana" {
                let node = ed25519_derive(&*seed, &path).unwrap();
                let key: [u8; 32] = node[..32].try_into().unwrap();
                bitcoin::base58::encode(&SigningKey::from_bytes(&key).verifying_key().to_bytes())
            } else {
                let public = master
                    .derive_priv(&secp, &path)
                    .unwrap()
                    .to_priv()
                    .public_key(&secp);
                match coin {
                    "ethereum" => ethereum_address(public),
                    "tron" => tron_address(public),
                    "cosmos" => cosmos_address(public).unwrap(),
                    "litecoin" | "dogecoin" => {
                        let payload =
                            bitcoin::base58::decode_check(item["address"].as_str().unwrap())
                                .unwrap();
                        assert_eq!(payload[0], if coin == "litecoin" { 48 } else { 30 });
                        assert_eq!(
                            &payload[1..],
                            &hash160::Hash::hash(&public.to_bytes()).to_byte_array()
                        );
                        item["address"].as_str().unwrap().to_owned()
                    }
                    _ => Address::p2pkh(public, Network::Bitcoin).to_string(),
                }
            };
            assert_eq!(item["address"], expected);
        }
        assert_eq!(result["secret"], true);
        assert!(wallets.iter().all(|item| item.get("mnemonic").is_none() && item.get("private_key_hex").is_none()));
    }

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
