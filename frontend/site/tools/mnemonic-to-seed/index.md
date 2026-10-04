# Mnemonic to Seed Converter — Overview

> Learn the distinction between a mnemonic phrase and its derived seed.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

BIP39 derives a binary seed from a mnemonic and an optional passphrase. A different passphrase produces a different seed; there is no reliable warning that you entered the wrong passphrase.

## Planned workflow

1. Review the mnemonic standard.
2. Derive the seed locally.
3. Confirm the intended wallet without exposing either secret.

## Security and privacy

Do not enter a seed phrase, private key or extended private key into this preview. Future secret-handling tools must run locally without sending sensitive inputs to the backend.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
