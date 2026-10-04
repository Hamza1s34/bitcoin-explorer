# Bitcoin Message Sign & Verify — Overview

> Understand the difference between message signing and transaction authorization.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

A message signature can demonstrate control under a supported signing scheme. It does not establish a person’s identity or authorize a payment; address-type and scheme compatibility must be explicit.

## Planned workflow

1. Choose a supported message-signing scheme.
2. Inspect the exact message.
3. Sign locally or verify using public information.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
