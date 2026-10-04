use bitcoin::{
    Network, Witness, blockdata::constants::genesis_block, consensus::encode::serialize_hex,
};
use qbitcoin_tools_core::{MAX_MONEY, PUBLIC_TOOLS, calculate, decimal};
use serde_json::{Value, json};

const ADDRESS: &str = "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa";
fn run(tool: &str, p: Value) -> Value {
    calculate(tool, p).unwrap()
}

#[test]
fn units_are_exact_at_satoshi_and_supply_boundaries() {
    assert_eq!(
        run(
            "btc-satoshi-converter",
            json!({"value":"0.00000001","unit":"btc"})
        ),
        json!({"satoshi":"1","btc":"0.00000001"})
    );
    assert_eq!(
        run("btc-to-satoshi", json!({"value":"21000000","unit":"btc"}))["satoshi"],
        MAX_MONEY.to_string()
    );
    assert_eq!(
        run(
            "btc-satoshi-converter",
            json!({"value":"100000001","unit":"satoshi"})
        )["btc"],
        "1.00000001"
    );
    for value in [
        "-1",
        "NaN",
        "1e-8",
        "0.000000001",
        "21000000.00000001",
        " 1",
        "1.",
        ".1",
        "1,000",
    ] {
        assert!(decimal(value, 8, MAX_MONEY).is_err(), "{value}");
    }
    assert_eq!(decimal("0001.00", 8, MAX_MONEY), Ok(100_000_000));
}
#[test]
fn fee_uses_ceiling_and_never_float_money() {
    assert_eq!(
        run(
            "bitcoin-fee-estimator",
            json!({"vsize":141,"rate_sat_vb":"1.001"})
        )["fee_sat"],
        "142"
    );
    assert!(
        calculate(
            "bitcoin-fee-estimator",
            json!({"vsize":0,"rate_sat_vb":"1"})
        )
        .is_err()
    );
    assert!(
        calculate(
            "bitcoin-fee-estimator",
            json!({"vsize":1_000_001,"rate_sat_vb":"1"})
        )
        .is_err()
    );
    assert!(
        calculate(
            "bitcoin-fee-estimator",
            json!({"vsize":141,"rate_sat_vb":"1.0001"})
        )
        .is_err()
    );
}
#[test]
fn rbf_covers_changed_size_incremental_fee_and_strict_rate_improvement() {
    let r = run(
        "rbf-calculator",
        json!({"original_fee_sat":"1000","original_vsize":100,"replacement_vsize":200,"target_rate_sat_vb":"1","incremental_rate_sat_vb":"0.1"}),
    );
    assert_eq!(r["replacement_fee_sat"], "2001");
    assert_eq!(r["additional_fee_sat"], "1001");
    let r = run(
        "rbf-calculator",
        json!({"original_fee_sat":"1000","original_vsize":200,"replacement_vsize":100,"target_rate_sat_vb":"1","incremental_rate_sat_vb":"0.1"}),
    );
    assert_eq!(r["replacement_fee_sat"], "1010");
    assert_eq!(r["policy_acceptance_guaranteed"], false);
    assert!(calculate("rbf-calculator",json!({"original_fee_sat":"1","original_vsize":0,"replacement_vsize":100,"target_rate_sat_vb":"1","incremental_rate_sat_vb":"0.1"})).is_err());
}
#[test]
fn cpfp_targets_the_entire_package_and_handles_already_sufficient_parent() {
    let p = json!({"parent_fee_sat":"100","parent_vsize":100,"child_vsize":100,"target_rate_sat_vb":"2.001"});
    assert_eq!(run("cpfp-calculator", p.clone())["child_fee_sat"], "301");
    let mut p = p;
    p["parent_fee_sat"] = json!("999");
    assert_eq!(run("cpfp-calculator", p.clone())["child_fee_sat"], "0");
    p["child_vsize"] = json!(0);
    assert!(calculate("cpfp-calculator", p).is_err());
}
#[test]
fn subsidy_matches_consensus_halving_boundaries_and_zero_after_exhaustion() {
    for (height, expected) in [
        (0, "5000000000"),
        (209999, "5000000000"),
        (210000, "2500000000"),
        (840000, "312500000"),
        (6930000, "0"),
        (13440000, "0"),
        (u32::MAX, "0"),
    ] {
        let r = run(
            "bitcoin-block-reward-calculator",
            json!({"height":height,"network":"mainnet","fees_sat":"123"}),
        );
        assert_eq!(r["subsidy_sat"], expected);
        assert_eq!(
            r["reward_sat"],
            (expected.parse::<u64>().unwrap() + 123).to_string()
        );
    }
    assert_eq!(
        run(
            "bitcoin-block-reward-calculator",
            json!({"height":150,"network":"regtest","fees_sat":"0"})
        )["subsidy_sat"],
        "2500000000"
    );
}
#[test]
fn countdown_treats_height_as_last_mined_block() {
    assert_eq!(
        run(
            "bitcoin-halving-countdown",
            json!({"height":839999,"network":"mainnet"})
        )["remaining_blocks"],
        1
    );
    assert_eq!(
        run(
            "bitcoin-halving-countdown",
            json!({"height":840000,"network":"mainnet"})
        )["next_height"],
        1050000
    );
    assert_eq!(
        run(
            "bitcoin-difficulty-adjustment",
            json!({"height":2015,"network":"mainnet"})
        )["remaining_blocks"],
        1
    );
    assert_eq!(
        run(
            "bitcoin-difficulty-adjustment",
            json!({"height":2016,"network":"mainnet"})
        )["remaining_blocks"],
        2016
    );
    assert!(
        calculate(
            "bitcoin-difficulty-adjustment",
            json!({"height":1,"network":"regtest"})
        )
        .is_err()
    );
    assert!(
        run(
            "bitcoin-halving-countdown",
            json!({"height":u32::MAX,"network":"mainnet"})
        )["next_height"]
            .as_u64()
            .unwrap()
            > u64::from(u32::MAX)
    );
}
#[test]
fn addresses_require_checksums_and_the_selected_network() {
    assert_eq!(
        run(
            "bitcoin-address-validator",
            json!({"address":ADDRESS,"network":"mainnet"})
        )["type"],
        "p2pkh"
    );
    assert!(
        calculate(
            "bitcoin-address-validator",
            json!({"address":ADDRESS,"network":"testnet"})
        )
        .is_err()
    );
    assert!(
        calculate(
            "bitcoin-address-validator",
            json!({"address":"1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNb","network":"mainnet"})
        )
        .is_err()
    );
    assert!(
        calculate(
            "bitcoin-address-validator",
            json!({"address":ADDRESS,"network":"ethereum"})
        )
        .is_err()
    );
}
#[test]
fn bip173_witness_vector_and_bip350_checksum_rules() {
    let r = run(
        "bech32-decoder",
        json!({"address":"bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4","network":"mainnet"}),
    );
    assert_eq!(
        r["witness_program"],
        "751e76e8199196d454941c45d1b3a323f1433bd6"
    );
    assert_eq!(r["encoding"], "bech32");
    for invalid in [
        "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kg3g4ty",
        "bc1Qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
        ADDRESS,
    ] {
        assert!(
            calculate(
                "bech32-decoder",
                json!({"address":invalid,"network":"mainnet"})
            )
            .is_err()
        );
    }
    assert_eq!(
        run(
            "bech32-decoder",
            json!({"operation":"encode","network":"mainnet","version":0,"program_hex":"751e76e8199196d454941c45d1b3a323f1433bd6"})
        )["address"],
        "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4"
    );
    let taproot = run(
        "bech32-decoder",
        json!({"operation":"encode","network":"mainnet","version":1,"program_hex":"a60869f0dbcf1dc659c9cecbaf8050135ea9e8cdc487053f1dc6880949dc684c"}),
    );
    assert_eq!(
        taproot["address"],
        "bc1p5cyxnuxmeuwuvkwfem96lqzszd02n6xdcjrs20cac6yqjjwudpxqkedrcr"
    );
    assert_eq!(taproot["encoding"], "bech32m");
}
#[test]
fn payment_uri_encodes_utf8_and_parameter_delimiters() {
    let r = run(
        "bitcoin-uri-generator",
        json!({"address":ADDRESS,"network":"mainnet","amount_btc":"0.00000001","label":"Ali & Sons","message":"₿"}),
    );
    assert_eq!(
        r["uri"],
        format!("bitcoin:{ADDRESS}?amount=0.00000001&label=Ali%20%26%20Sons&message=%E2%82%BF")
    );
    assert!(
        calculate(
            "bitcoin-uri-generator",
            json!({"address":ADDRESS,"network":"mainnet","amount_btc":"0.000000001"})
        )
        .is_err()
    );
}
#[test]
fn script_decoding_checks_truncated_pushes() {
    assert_eq!(
        run(
            "bitcoin-script-decoder",
            json!({"hex":"76a914751e76e8199196d454941c45d1b3a323f1433bd688ac"})
        )["bytes"],
        25
    );
    for bad in ["01", "4c02ff", "xx"] {
        assert!(calculate("bitcoin-script-decoder", json!({"hex":bad})).is_err());
    }
}
#[test]
fn genesis_txid_size_decoder_and_trailing_bytes() {
    let tx = &genesis_block(Network::Bitcoin).txdata[0];
    let hex = serialize_hex(tx);
    for tool in [
        "bitcoin-txid-calculator",
        "bitcoin-transaction-decoder",
        "bitcoin-transaction-size-calculator",
    ] {
        let r = run(tool, json!({"hex":hex,"network":"mainnet"}));
        assert_eq!(
            r["txid"],
            "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b"
        );
        assert_eq!(r["bytes"], 204);
        assert_eq!(r["weight"], 816);
        assert_eq!(r["vsize"], 204);
        assert!(calculate(tool, json!({"hex":format!("{hex}00"),"network":"mainnet"})).is_err());
    }
    let r = run(
        "bitcoin-transaction-decoder",
        json!({"hex":hex,"network":"mainnet"}),
    );
    assert_eq!(r["outputs"][0]["value_sat"], "5000000000");
    assert_eq!(r["coinbase"], true);
    assert_eq!(r["signals_rbf"], false);
}
#[test]
fn witness_changes_wtxid_but_preserves_txid_and_rounds_vsize_up() {
    let mut tx = genesis_block(Network::Bitcoin).txdata.remove(0);
    let original = tx.compute_txid().to_string();
    tx.input[0].witness = Witness::from_slice(&[&[1u8, 2, 3][..]]);
    let r = run(
        "bitcoin-txid-calculator",
        json!({"hex":serialize_hex(&tx),"network":"mainnet"}),
    );
    assert_eq!(r["txid"], original);
    assert_ne!(r["txid"], r["wtxid"]);
    assert_eq!(r["weight"], 823);
    assert_eq!(r["vsize"], 206);
}
#[test]
fn fiat_conversion_rounds_half_up_with_an_explicit_user_supplied_price() {
    let r = run(
        "bitcoin-price-calculator",
        json!({"btc":"0.00000001","price_per_btc":"500000.00","currency":"USD"}),
    );
    assert_eq!(r["value"], "0.01");
    assert_eq!(r["source"], "user_supplied_price");
    assert!(
        calculate(
            "bitcoin-price-calculator",
            json!({"btc":"1","price_per_btc":"1","currency":"usd"})
        )
        .is_err()
    );
}
#[test]
fn confirmation_duration_is_an_expectation_not_an_inclusion_promise() {
    let r = run("bitcoin-confirmation-estimator", json!({"target_blocks":6}));
    assert_eq!(r["expected_seconds"], 3600);
    assert_eq!(r["mempool_inclusion_guaranteed"], false);
    for count in [0, 1009] {
        assert!(
            calculate(
                "bitcoin-confirmation-estimator",
                json!({"target_blocks":count})
            )
            .is_err()
        );
    }
}
#[test]
fn every_public_tool_rejects_missing_inputs_and_secret_fields() {
    for tool in PUBLIC_TOOLS {
        assert!(calculate(tool, json!({})).is_err(), "{tool}");
        assert!(
            calculate(
                tool,
                json!({"mnemonic":"sentinel","private_key":"sentinel"})
            )
            .is_err(),
            "{tool}"
        );
    }
    assert!(calculate("bitcoin-wallet-generator", json!({})).is_err());
}
