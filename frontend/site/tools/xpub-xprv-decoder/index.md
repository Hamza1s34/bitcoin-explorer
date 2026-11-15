# XPUB / XPRV Decoder

> Understand extended-key metadata and the risks of sharing it.

Mode: Runs locally.

## About this tool

Extended keys contain key material and derivation metadata. An extended private key is a secret. An extended public key can reveal related addresses and financial activity.

## How to use this tool

1. Identify the extended-key type
2. Decode its metadata locally
3. Review privacy implications before sharing anything

## Supported behavior

Standard xpub/xprv/tpub/tprv encodings. Public output still exposes wallet relationships.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Wallet Generator & Creator](https://qbitcoin.live/tools/bitcoin-wallet-generator/index.md)
- [Ethereum Wallet Generator & Creator](https://qbitcoin.live/tools/ethereum-wallet-generator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
