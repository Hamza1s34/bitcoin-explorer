# Transaction Confirmation Estimator — Overview

> Learn why confirmation-time estimates remain uncertain.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

An estimate can consider transaction fee rate and current mempool conditions. Block arrival times and incoming transactions vary, so an estimated window is not a guaranteed confirmation time.

## Planned workflow

1. Look up the transaction’s public identifier.
2. Check fee rate and current network conditions.
3. Reassess the estimate as conditions change.

## Security and privacy

Network conditions and prices change. Future results must identify their network, source and update time. Treat estimates as estimates, not guarantees.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
