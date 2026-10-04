# PSBT Combiner & Finalizer — Overview

> Understand combining signatures and preparing a transaction for extraction.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Combining merges compatible PSBT information; finalizing constructs the required final spending data where possible. Neither step should silently authorize signing or network broadcast.

## Planned workflow

1. Check that PSBTs describe the same transaction.
2. Combine compatible information locally.
3. Review the final transaction before any broadcast.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
