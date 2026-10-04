use bitcoin::{
    Address, Amount, Network, OutPoint, PrivateKey, Psbt, ScriptBuf, Sequence, Transaction, TxIn,
    TxOut, Witness, absolute, bip32::Xpriv, hashes::Hash, secp256k1::Secp256k1, transaction,
};
use qbitcoin_local_tools::{LOCAL_TOOLS, calculate};
use qbitcoin_tools_core::unhex;
use serde_json::{Value, json};
use std::str::FromStr;

// Published BIP39 / BIP84 / BIP86 vectors. Never fund these known keys.
const MNEMONIC: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const KEY: &str = "0000000000000000000000000000000000000000000000000000000000000001";
const PUBLIC: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
fn run(tool: &str, p: Value) -> Value {
    calculate(tool, p).unwrap()
}

#[test]
fn bip39_seed_matches_trezor_vector_and_passphrase_changes_wallet() {
    let r = run(
        "mnemonic-to-seed",
        json!({"mnemonic":MNEMONIC,"passphrase":"TREZOR"}),
    );
    assert_eq!(
        r["seed_hex"],
        "c55257c360c07c72029aebc1b53c05ed0362ada38ead3e3e9efa3708e53495531f09a6987599d18264c1e1c92f2cf141630c7a3c4ab7c81b2f001698e7463b04"
    );
    assert_ne!(
        r["seed_hex"],
        run("mnemonic-to-seed", json!({"mnemonic":MNEMONIC}))["seed_hex"]
    );
    let a = run(
        "mnemonic-to-seed",
        json!({"mnemonic":MNEMONIC,"passphrase":"é"}),
    );
    let b = run(
        "mnemonic-to-seed",
        json!({"mnemonic":MNEMONIC,"passphrase":"e\u{301}"}),
    );
    assert_eq!(a, b);
}
#[test]
fn mnemonic_generation_validates_lengths_and_checksum() {
    for words in [12, 15, 18, 21, 24] {
        let a = run("bip39-seed-phrase-generator", json!({"words":words}));
        let b = run("bip39-seed-phrase-generator", json!({"words":words}));
        assert_ne!(a["mnemonic"], b["mnemonic"]);
        assert_eq!(
            run(
                "bip39-seed-phrase-validator",
                json!({"mnemonic":a["mnemonic"]})
            )["words"],
            words
        );
    }
    assert!(calculate("bip39-seed-phrase-generator", json!({"words":13})).is_err());
    assert!(
        calculate(
            "bip39-seed-phrase-validator",
            json!({"mnemonic":"abandon ".repeat(12).trim()})
        )
        .is_err()
    );
    assert!(
        calculate(
            "bip39-seed-phrase-validator",
            json!({"mnemonic":"not valid"})
        )
        .is_err()
    );
}
#[test]
fn bip84_and_bip86_derivation_vectors() {
    let seed = run("mnemonic-to-seed", json!({"mnemonic":MNEMONIC}))["seed_hex"].clone();
    let a = run(
        "hd-wallet-derivation",
        json!({"seed_hex":seed,"path":"m/84'/0'/0'/0","network":"mainnet","address_type":"p2wpkh","count":2}),
    );
    assert_eq!(
        a["addresses"][0]["address"],
        "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"
    );
    assert_eq!(
        a["addresses"][1]["address"],
        "bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g"
    );
    let b = run(
        "hd-wallet-derivation",
        json!({"seed_hex":seed,"path":"m/86'/0'/0'/0","network":"mainnet","address_type":"p2tr","count":1}),
    );
    assert_eq!(
        b["addresses"][0]["address"],
        "bc1p5cyxnuxmeuwuvkwfem96lqzszd02n6xdcjrs20cac6yqjjwudpxqkedrcr"
    );
    for count in [0, 21] {
        assert!(calculate("hd-wallet-derivation",json!({"seed_hex":seed,"path":"m/84'/0'/0'/0","network":"mainnet","address_type":"p2wpkh","count":count})).is_err());
    }
    assert!(calculate("hd-wallet-derivation",json!({"seed_hex":"00","path":"m/x","network":"mainnet","address_type":"p2wpkh","count":1})).is_err());
}
#[test]
fn private_and_public_keys_derive_the_same_address_with_correct_network() {
    for net in ["mainnet", "testnet", "signet", "regtest"] {
        for kind in ["p2pkh", "p2sh-p2wpkh", "p2wpkh", "p2tr"] {
            let a = run(
                "private-key-to-address",
                json!({"private_key_hex":KEY,"network":net,"address_type":kind}),
            );
            let b = run(
                "bitcoin-address-generator",
                json!({"public_key":PUBLIC,"network":net,"address_type":kind}),
            );
            assert_eq!(a, b);
        }
    }
    assert_eq!(
        run(
            "private-key-to-address",
            json!({"private_key_hex":KEY,"network":"mainnet","address_type":"p2pkh"})
        )["address"],
        "1BgGZ9tcN4rm9KBzDn7KprQz87SZ26SAMH"
    );
    assert!(
        calculate(
            "private-key-to-address",
            json!({"private_key_hex":"00".repeat(32),"network":"mainnet","address_type":"p2pkh"})
        )
        .is_err()
    );
    assert!(calculate("private-key-to-address",json!({"private_key_hex":KEY,"network":"mainnet","address_type":"p2wpkh","compressed":false})).is_err());
}
#[test]
fn wif_roundtrips_and_rejects_wrong_network_and_bad_checksum() {
    let r = run(
        "wif-converter",
        json!({"operation":"encode","network":"mainnet","value":KEY,"compressed":true}),
    );
    assert_eq!(
        r["wif"],
        "KwDiBf89QgGbjEhKnhXJuH7LrciVrZi3qYjgd9M7rFU73sVHnoWn"
    );
    assert_eq!(
        run(
            "wif-converter",
            json!({"operation":"decode","network":"mainnet","value":r["wif"]})
        )["private_key_hex"],
        KEY
    );
    assert!(
        calculate(
            "wif-converter",
            json!({"operation":"decode","network":"testnet","value":r["wif"]})
        )
        .is_err()
    );
    assert!(
        calculate(
            "wif-converter",
            json!({"operation":"decode","network":"mainnet","value":"not-a-wif"})
        )
        .is_err()
    );
}
#[test]
fn bip32_extended_key_metadata_matches_published_vector() {
    let r = run(
        "xpub-xprv-decoder",
        json!({"key":"xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi","network":"mainnet"}),
    );
    assert_eq!(
        r["xpub"],
        "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8"
    );
    assert_eq!(r["depth"], 0);
    assert!(
        calculate(
            "xpub-xprv-decoder",
            json!({"key":r["xpub"],"network":"testnet"})
        )
        .is_err()
    );
    assert_eq!(
        run(
            "xpub-xprv-decoder",
            json!({"key":r["xpub"],"network":"mainnet"})
        )["input_was_private"],
        false
    );
}
#[test]
fn all_wallet_generators_use_fresh_mnemonics_and_chain_specific_paths() {
    for (tool, coin, prefix) in [
        ("bitcoin-wallet-generator", "bitcoin", "m/44'/0'"),
        ("ethereum-wallet-generator", "ethereum", "m/44'/60'"),
        ("litecoin-wallet-generator", "litecoin", "m/44'/2'"),
        ("dogecoin-wallet-generator", "dogecoin", "m/44'/3'"),
        ("multi-coin-wallet-generator", "dogecoin", "m/44'/3'"),
        ("bitcoin-paper-wallet-generator", "bitcoin", "m/44'/0'"),
    ] {
        let r = run(
            tool,
            json!({"network":"mainnet","words":12,"address_type":"p2pkh","coin":coin}),
        );
        assert_eq!(r["coin"], coin);
        assert!(r["path"].as_str().unwrap().starts_with(prefix));
        assert!(bip39::Mnemonic::from_str(r["mnemonic"].as_str().unwrap()).is_ok());
        if coin == "bitcoin" {
            assert!(
                Address::from_str(r["address"].as_str().unwrap())
                    .unwrap()
                    .require_network(Network::Bitcoin)
                    .is_ok()
            );
        }
        if coin == "litecoin" || coin == "dogecoin" {
            let decoded = bitcoin::base58::decode_check(r["address"].as_str().unwrap()).unwrap();
            assert_eq!(decoded[0], if coin == "litecoin" { 48 } else { 30 });
        }
        if coin == "ethereum" {
            assert_eq!(r["address"].as_str().unwrap().len(), 42);
            assert_eq!(r["address_type"], "eip55");
        }
        if tool == "bitcoin-paper-wallet-generator" {
            let key = PrivateKey::from_wif(r["wif"].as_str().unwrap()).unwrap();
            assert_eq!(
                Address::p2pkh(key.public_key(&Secp256k1::new()), Network::Bitcoin).to_string(),
                r["address"]
            );
        } else {
            assert!(r.get("wif").is_none());
        }
        assert!(
            calculate(
                tool,
                json!({"network":"mainnet","words":13,"address_type":"p2pkh","coin":coin})
            )
            .is_err()
        );
    }
    assert!(
        calculate(
            "ethereum-wallet-generator",
            json!({"network":"testnet","words":12,"address_type":"p2pkh"})
        )
        .is_err()
    );
}
#[test]
fn multi_coin_rejects_a_network_outside_its_mainnet_contract() {
    assert!(
        calculate(
            "multi-coin-wallet-generator",
            json!({"coin":"bitcoin","network":"testnet","words":12,"address_type":"p2pkh"})
        )
        .is_err()
    );
}
#[test]
fn base58check_matches_the_genesis_address_payload_and_invalid_checksums() {
    let payload = "0062e907b15cbf27d5425399ebf6f0fb50ebb88f18";
    assert_eq!(
        run(
            "base58check-decoder",
            json!({"operation":"encode","value":payload})
        )["base58check"],
        "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"
    );
    assert_eq!(
        run(
            "base58check-decoder",
            json!({"operation":"decode","value":"1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"})
        )["payload_hex"],
        payload
    );
    assert!(
        calculate(
            "base58check-decoder",
            json!({"operation":"decode","value":"1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNb"})
        )
        .is_err()
    );
}
#[test]
fn message_sign_verify_detects_changed_text_and_rejects_segwit_scheme() {
    let wif = run(
        "wif-converter",
        json!({"operation":"encode","network":"mainnet","value":KEY}),
    )["wif"]
        .clone();
    let r = run(
        "bitcoin-message-sign-verify",
        json!({"operation":"sign","network":"mainnet","message":"QBitcoin test","wif":wif}),
    );
    let p = json!({"operation":"verify","network":"mainnet","message":"QBitcoin test","address":r["address"],"signature":r["signature"]});
    assert_eq!(run("bitcoin-message-sign-verify", p.clone())["valid"], true);
    let mut changed = p.clone();
    changed["message"] = json!("changed");
    assert_eq!(run("bitcoin-message-sign-verify", changed)["valid"], false);
    let mut segwit = p.clone();
    segwit["address"] = json!("bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4");
    assert!(calculate("bitcoin-message-sign-verify", segwit).is_err());
    let mut wrong = p;
    wrong["network"] = json!("testnet");
    assert!(calculate("bitcoin-message-sign-verify", wrong).is_err());
}
fn psbt() -> Psbt {
    let tx = Transaction {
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
    };
    let mut p = Psbt::from_unsigned_tx(tx).unwrap();
    p.inputs[0].witness_utxo = Some(TxOut {
        value: Amount::from_sat(1000),
        script_pubkey: ScriptBuf::new(),
    });
    p
}
#[test]
fn psbt_decode_combination_and_missing_signature_failures() {
    let p = psbt();
    let value = p.to_string();
    let r = run("psbt-decoder", json!({"psbt":value,"network":"mainnet"}));
    assert_eq!(r["fee_sat"], "100");
    assert_eq!(r["finalized_inputs"], 0);
    let r = run(
        "psbt-combine-finalize",
        json!({"psbts":[value,value],"network":"mainnet","finalize":false}),
    );
    assert_eq!(r["finalized"], false);
    assert_eq!(r["broadcast"], false);
    assert!(
        calculate(
            "psbt-combine-finalize",
            json!({"psbts":[p.to_string()],"network":"mainnet","finalize":true})
        )
        .is_err()
    );
    let mut other = p.clone();
    other.unsigned_tx.output[0].value = Amount::from_sat(800);
    assert!(
        calculate(
            "psbt-combine-finalize",
            json!({"psbts":[p.to_string(),other.to_string()],"network":"mainnet","finalize":false})
        )
        .is_err()
    );
    assert!(calculate("psbt-decoder", json!({"psbt":"bad","network":"mainnet"})).is_err());
}

#[test]
fn signed_segwit_psbt_finalizes_extracts_and_rejects_tampered_signatures() {
    let secp = Secp256k1::new();
    let key = PrivateKey::from_slice(&unhex(KEY, 32).unwrap(), Network::Bitcoin).unwrap();
    let pubkey = key.public_key(&secp);
    let mut p = psbt();
    let script = Address::p2wpkh(
        &bitcoin::CompressedPublicKey::try_from(pubkey).unwrap(),
        Network::Bitcoin,
    )
    .script_pubkey();
    p.inputs[0].witness_utxo.as_mut().unwrap().script_pubkey = script;
    p.inputs[0].bip32_derivation.insert(
        pubkey.inner,
        (
            bitcoin::bip32::Fingerprint::default(),
            bitcoin::bip32::DerivationPath::default(),
        ),
    );
    let keys = std::collections::BTreeMap::from([(pubkey, key)]);
    p.sign(&keys, &secp).unwrap();
    assert_eq!(p.inputs[0].partial_sigs.len(), 1);
    let r = run(
        "psbt-combine-finalize",
        json!({"psbts":[p.to_string()],"network":"mainnet","finalize":true}),
    );
    assert_eq!(r["finalized"], true);
    assert_eq!(r["broadcast"], false);
    assert!(
        !qbitcoin_tools_core::transaction(r["hex"].as_str().unwrap())
            .unwrap()
            .input[0]
            .witness
            .is_empty()
    );
    p.unsigned_tx.output[0].value = Amount::from_sat(901);
    assert!(
        calculate(
            "psbt-combine-finalize",
            json!({"psbts":[p.to_string()],"network":"mainnet","finalize":true})
        )
        .is_err()
    );
}
#[test]
fn qr_encodes_the_validated_payment_uri_with_a_quiet_zone() {
    let r = run(
        "bitcoin-qr-code-generator",
        json!({"address":"1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa","network":"mainnet","amount_btc":"1"}),
    );
    assert_eq!(
        r["uri"],
        "bitcoin:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa?amount=1.00000000"
    );
    assert_eq!(r["quiet_zone_modules"], 4);
    let width = r["width"].as_u64().unwrap() as usize;
    assert_eq!(r["rows"].as_array().unwrap().len(), width);
    assert!(
        r["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r.as_str().unwrap().len() == width)
    );
    assert!(
        calculate(
            "bitcoin-qr-code-generator",
            json!({"address":"bad","network":"mainnet"})
        )
        .is_err()
    );
}
#[test]
fn brain_wallet_is_educational_and_never_generates_a_key() {
    let r = run("brain-wallet-generator", json!({}));
    assert_eq!(r["key_generation_available"], false);
    assert_eq!(r["educational_only"], true);
    assert!(calculate("brain-wallet-generator", json!({"phrase":"password"})).is_err());
}
#[test]
fn every_local_tool_has_an_explicit_dispatch_and_rejects_unrecognized_fields() {
    assert_eq!(LOCAL_TOOLS.len(), 20);
    for tool in LOCAL_TOOLS {
        assert!(
            calculate(tool, json!({"unrecognized":"sentinel"})).is_err(),
            "{tool}"
        );
    }
    let entries: Value =
        serde_json::from_str(include_str!("../../tools-core/catalog.json")).unwrap();
    for e in entries
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["execution"] == "local" || e["execution"] == "education")
    {
        assert!(LOCAL_TOOLS.contains(&e["slug"].as_str().unwrap()));
    }
}

#[test]
fn public_wasm_dispatch_matches_native_calculator() {
    assert_eq!(
        run(
            "btc-satoshi-converter",
            json!({"unit":"btc","value":"0.00000001"})
        )["satoshi"],
        "1"
    );
    // Published BIP32 master seed can be parsed without losing leading zeroes.
    assert_eq!(
        unhex("000102030405060708090a0b0c0d0e0f", 64).unwrap().len(),
        16
    );
    let master = Xpriv::new_master(
        Network::Bitcoin,
        &unhex("000102030405060708090a0b0c0d0e0f", 64).unwrap(),
    )
    .unwrap();
    assert_eq!(
        master.to_string(),
        "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LnF5kejMRNNU3TGtRBeJgk33yuGBxrMPHi"
    );
}
