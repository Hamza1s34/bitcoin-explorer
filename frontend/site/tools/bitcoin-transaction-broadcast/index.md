# Raw Transaction Broadcaster — Overview

> Understand the explicit review step before broadcasting a signed transaction.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Broadcasting submits an already signed transaction to the Bitcoin network. A future QBitcoin broadcaster must show the intended network and transaction details before an explicit user action.

## Planned workflow

1. Review the signed transaction.
2. Confirm network, outputs and fee.
3. Explicitly authorize broadcast.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
