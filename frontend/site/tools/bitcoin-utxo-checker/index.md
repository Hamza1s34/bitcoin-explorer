# UTXO Checker

> Check a Bitcoin mainnet transaction outpoint for an unspent output.

Mode: Public network data.

## About this tool

Bitcoin balances come from unspent transaction outputs. A checker needs current network information, and unconfirmed or recently spent outputs may change before the next refresh.

## Supported behavior

Check one Bitcoin mainnet outpoint, including the provider's mempool view. Avoids downloading an address's entire UTXO set.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Public blockchain lookups are shared with data providers. Results show their network, source and timestamp. Broadcast requires a separate explicit action after reviewing the transaction outputs and fee.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
