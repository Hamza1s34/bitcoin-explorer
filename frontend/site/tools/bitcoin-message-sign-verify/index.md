# Bitcoin Message Sign & Verify

> Understand the difference between message signing and transaction authorization.

Mode: Runs locally.

## About this tool

A message signature can demonstrate control under a supported signing scheme. It does not establish a person’s identity or authorize a payment; address-type and scheme compatibility must be explicit.

## How to use this tool

1. Choose a supported message-signing scheme
2. Inspect the exact message
3. Sign locally or verify using public information

## Supported behavior

Legacy Bitcoin signed messages for P2PKH only. This does not sign a payment or prove a person's identity.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Raw Transaction Decoder](https://qbitcoin.live/tools/bitcoin-transaction-decoder/index.md)
- [Raw Transaction Broadcaster](https://qbitcoin.live/tools/bitcoin-transaction-broadcast/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
