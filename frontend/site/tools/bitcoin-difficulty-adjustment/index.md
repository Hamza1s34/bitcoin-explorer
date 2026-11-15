# Difficulty Adjustment Countdown

> Learn how a countdown estimates the next Bitcoin difficulty adjustment.

Mode: Runs locally.

## About this tool

Bitcoin periodically adjusts proof-of-work difficulty. A remaining-block count is clearer than an exact clock prediction because future block arrival times are unknown.

## How to use this tool

1. Check the current block height
2. Review blocks remaining in the adjustment period
3. Treat the projected date as an estimate

## Supported behavior

Block-based countdown. Clock time uses the target spacing; regtest has retargeting disabled.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Transaction Confirmation Estimator](https://qbitcoin.live/tools/bitcoin-confirmation-estimator/index.md)
- [Bitcoin Mempool Dashboard](https://qbitcoin.live/tools/bitcoin-mempool/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
