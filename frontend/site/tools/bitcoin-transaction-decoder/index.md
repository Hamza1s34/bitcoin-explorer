# Raw Transaction Decoder — Overview

> Learn what a Bitcoin transaction decoder can reveal without broadcasting.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Decoding makes transaction inputs, outputs and structure readable. It does not send the transaction, establish its confirmation status, or prove that all signatures and spending conditions are valid.

## Planned workflow

1. Provide transaction hex in a future decoder.
2. Inspect inputs and output values.
3. Review the decoded structure without broadcasting.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
