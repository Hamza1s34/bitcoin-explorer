# PSBT Decoder — Overview

> Inspect the purpose of a partially signed Bitcoin transaction.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

A PSBT packages transaction details and information used by signing participants. Decoding it should make the intended inputs, outputs and signing state understandable without signing or broadcasting.

## Planned workflow

1. Provide a PSBT in a future local decoder.
2. Inspect transaction and signing metadata.
3. Verify every output independently.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
