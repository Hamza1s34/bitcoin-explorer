# Base58Check Encoder Decoder

> Understand Base58Check payloads, version bytes and checksums.

Mode: Runs locally.

## About this tool

Base58Check encodes versioned data with a checksum. Different payloads may represent public addresses or private key exports; checksum validity alone does not establish that a payload is safe to share.

## How to use this tool

1. Identify the expected payload type
2. Decode or encode locally
3. Review the version and checksum result

## Supported behavior

Runs locally because Base58Check can contain private keys. This encoding is not encryption.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [BTC to Satoshi Converter](https://qbitcoin.live/tools/btc-satoshi-converter/index.md)
- [BTC to Fiat Calculator](https://qbitcoin.live/tools/bitcoin-price-calculator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
