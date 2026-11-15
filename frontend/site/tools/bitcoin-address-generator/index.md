# Bitcoin Address Generator

> Generate a Bitcoin receiving address from a public key. Choose legacy, SegWit or Taproot and validate the intended network.

Mode: Runs locally.

## About this tool

Bitcoin has multiple address formats, including legacy, SegWit and Taproot. The chosen format must match the intended spending policy and the receiving network.

## How to use this tool

1. Choose the network
2. Choose an address type
3. Verify the resulting receiving address

## Supported behavior

Derive a receiving address from an existing public key. To create keys, use the wallet generator.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [UTXO Checker](https://qbitcoin.live/tools/bitcoin-utxo-checker/index.md)
- [Bitcoin Payment URI Generator](https://qbitcoin.live/tools/bitcoin-uri-generator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
