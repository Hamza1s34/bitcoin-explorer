# TXID Calculator

> Understand transaction identifiers and their distinction from witness identifiers.

Mode: Runs locally.

## About this tool

A transaction ID identifies a Bitcoin transaction using its non-witness serialization. Witness transactions also have a wtxid. A calculator should label the two instead of presenting them interchangeably.

## How to use this tool

1. Provide valid serialized transaction data
2. Calculate identifiers locally
3. Compare the labeled TXID and wtxid

## Supported behavior

Use the labeled inputs on the HTML page and review the result.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Raw Transaction Decoder](https://qbitcoin.live/tools/bitcoin-transaction-decoder/index.md)
- [Raw Transaction Broadcaster](https://qbitcoin.live/tools/bitcoin-transaction-broadcast/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
