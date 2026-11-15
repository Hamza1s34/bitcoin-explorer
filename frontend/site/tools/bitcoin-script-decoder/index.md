# Bitcoin Script Decoder

> Read the role of script bytes and opcodes in Bitcoin spending conditions.

Mode: Runs locally.

## About this tool

Script describes conditions that must be satisfied to spend an output. A readable opcode listing is useful for inspection, but it is not the same as complete consensus validation.

## How to use this tool

1. Select the script representation
2. Decode bytes to opcodes
3. Review the spending conditions and context

## Supported behavior

Opcode inspection only; this is not consensus validation.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Raw Transaction Decoder](https://qbitcoin.live/tools/bitcoin-transaction-decoder/index.md)
- [Raw Transaction Broadcaster](https://qbitcoin.live/tools/bitcoin-transaction-broadcast/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
