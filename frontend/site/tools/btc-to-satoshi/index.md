# BTC to Satoshi — Unit Conversion Guide

> A Bitcoin unit conversion guide: 1 BTC equals 100,000,000 satoshis. Read examples and the roadmap for QBitcoin’s decimal-safe converter.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Satoshis are Bitcoin’s smallest on-chain denomination. Exact conversion should use integer arithmetic or decimal-safe parsing rather than introduce floating-point rounding into money values.

## Planned workflow

1. Choose BTC or satoshis as the input unit.
2. Convert using 100,000,000 satoshis per BTC.
3. Review decimal precision before using the result.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
