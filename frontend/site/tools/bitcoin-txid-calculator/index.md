# TXID Calculator — Overview

> Understand transaction identifiers and their distinction from witness identifiers.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

A transaction ID identifies a Bitcoin transaction using its non-witness serialization. Witness transactions also have a wtxid. A calculator should label the two instead of presenting them interchangeably.

## Planned workflow

1. Provide valid serialized transaction data.
2. Calculate identifiers locally.
3. Compare the labeled TXID and wtxid.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
