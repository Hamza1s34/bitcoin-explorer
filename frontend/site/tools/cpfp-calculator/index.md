# CPFP Fee Calculator

> Learn how a child transaction can affect a transaction package’s fee rate.

Mode: Runs locally.

## About this tool

Child-pays-for-parent uses a child spending an available parent output. The combined fee and size help assess the package, but relay and mining policies can affect the result.

## How to use this tool

1. Review the parent and spendable output
2. Estimate the child’s size and fee
3. Assess the combined package fee rate

## Supported behavior

Single parent and child. Apply the child's standalone relay floor separately; package acceptance is not guaranteed.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Raw Transaction Decoder](https://qbitcoin.live/tools/bitcoin-transaction-decoder/index.md)
- [Raw Transaction Broadcaster](https://qbitcoin.live/tools/bitcoin-transaction-broadcast/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
