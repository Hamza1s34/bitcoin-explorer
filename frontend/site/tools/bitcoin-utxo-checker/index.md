# UTXO Checker — Overview

> Understand unspent outputs associated with a public Bitcoin address.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Bitcoin balances come from unspent transaction outputs. A checker needs current network information, and unconfirmed or recently spent outputs may change before the next refresh.

## Planned workflow

1. Choose the network.
2. Look up a public address.
3. Review output values and confirmation state.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
