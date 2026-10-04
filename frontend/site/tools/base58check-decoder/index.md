# Base58Check Encoder Decoder — Overview

> Understand Base58Check payloads, version bytes and checksums.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Base58Check encodes versioned data with a checksum. Different payloads may represent public addresses or private key exports; checksum validity alone does not establish that a payload is safe to share.

## Planned workflow

1. Identify the expected payload type.
2. Decode or encode locally.
3. Review the version and checksum result.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
