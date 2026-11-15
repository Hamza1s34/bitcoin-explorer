# UTXO Checker

> Check a Bitcoin mainnet transaction outpoint for an unspent output.

Mode: Public network data.

## About this tool

Bitcoin balances come from unspent transaction outputs. A checker needs current network information, and unconfirmed or recently spent outputs may change before the next refresh.

## How to use this tool

1. Select mainnet
2. Enter the transaction ID and output index
3. Review value and confirmation state

## Supported behavior

Check one Bitcoin mainnet outpoint, including the provider's mempool view. Avoids downloading an address's entire UTXO set.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Public blockchain lookups are shared with data providers. Results show their network, source and timestamp. Broadcast requires a separate explicit action after reviewing the transaction outputs and fee.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Address Generator](https://qbitcoin.live/tools/bitcoin-address-generator/index.md)
- [Bitcoin Payment URI Generator](https://qbitcoin.live/tools/bitcoin-uri-generator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
