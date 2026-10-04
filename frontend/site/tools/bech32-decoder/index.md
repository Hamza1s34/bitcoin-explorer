# Bech32 / Bech32m Encoder Decoder — Overview

> Understand checksummed encoding and Bitcoin witness address context.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Bech32 and Bech32m have different checksum constants. Correct Bitcoin address handling must also validate the witness version, program length and intended network rather than only decode text.

## Planned workflow

1. Choose the intended encoding operation.
2. Inspect the prefix and payload.
3. Check witness and network rules for Bitcoin addresses.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
