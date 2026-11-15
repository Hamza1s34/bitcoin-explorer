# Raw Transaction Broadcaster

> Understand the explicit review step before broadcasting a signed transaction.

Mode: Public network data.

## About this tool

Broadcasting submits an already signed transaction to the Bitcoin network. QBitcoin shows the mainnet transaction, outputs and a fee from fresh input lookups before explicit confirmation.

## How to use this tool

1. Review the signed transaction
2. Confirm network, outputs and fee
3. Explicitly authorize broadcast

## Supported behavior

Mainnet only. Review every output and the checked fee, then explicitly confirm broadcast. Up to 10 inputs and 25 outputs.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Public blockchain lookups are shared with data providers. Results show their network, source and timestamp. Broadcast requires a separate explicit action after reviewing the transaction outputs and fee.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Raw Transaction Decoder](https://qbitcoin.live/tools/bitcoin-transaction-decoder/index.md)
- [TXID Calculator](https://qbitcoin.live/tools/bitcoin-txid-calculator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
