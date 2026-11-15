# Private Key to Bitcoin Address

> Understand the relationship between a private key and Bitcoin addresses.

Mode: Runs locally.

## About this tool

One private key can correspond to different addresses depending on the public-key representation and script type. Import compatibility needs more information than an address alone.

## How to use this tool

1. Choose the network and script type
2. Derive the public information locally
3. Verify the address before any use

## Supported behavior

Use the labeled inputs on the HTML page and review the result.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Common questions

### Can a Bitcoin address be converted back to a private key?

No. This tool derives public addresses from a private key you already have. It cannot recover a private key from an address or public key, find another person’s key or recover a lost seed phrase.

### Why can one private key produce different Bitcoin addresses?

Network, public-key representation and script type affect the address. Confirm the intended format and import compatibility, and keep the input private key and any WIF output secret.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [WIF Converter](https://qbitcoin.live/tools/wif-converter/index.md)
- [Bitcoin Address Generator](https://qbitcoin.live/tools/bitcoin-address-generator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
