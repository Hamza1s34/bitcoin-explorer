# Bitcoin Script Decoder — Overview

> Read the role of script bytes and opcodes in Bitcoin spending conditions.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Script describes conditions that must be satisfied to spend an output. A readable opcode listing is useful for inspection, but it is not the same as complete consensus validation.

## Planned workflow

1. Select the script representation.
2. Decode bytes to opcodes.
3. Review the spending conditions and context.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
