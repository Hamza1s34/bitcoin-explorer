# CPFP Fee Calculator — Overview

> Learn how a child transaction can affect a transaction package’s fee rate.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Child-pays-for-parent uses a child spending an available parent output. The combined fee and size help assess the package, but relay and mining policies can affect the result.

## Planned workflow

1. Review the parent and spendable output.
2. Estimate the child’s size and fee.
3. Assess the combined package fee rate.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
