# Bitcoin Fee Estimator — Overview

> Learn how fee rate and virtual size affect a Bitcoin transaction fee.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

Bitcoin transaction fees depend on virtual size and the fee rate selected. An estimate based on mempool conditions can change quickly and cannot guarantee inclusion in a particular block.

## Planned workflow

1. Check the network and estimate timestamp.
2. Choose a target fee rate.
3. Review the fee for your transaction’s virtual size.

## Security and privacy

Network conditions and prices change. Future results must identify their network, source and update time. Treat estimates as estimates, not guarantees.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
