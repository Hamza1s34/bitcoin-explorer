# Raw Transaction Broadcaster

> Understand the explicit review step before broadcasting a signed transaction.

Status: development. Mode: Public network data.

## Supported behavior

Mainnet only. Review every output and the checked fee, then explicitly confirm broadcast. Up to 10 inputs and 25 outputs.

## Security and privacy

Public blockchain lookups are shared with data providers. Results show their network, source and timestamp. Broadcast requires a separate explicit action after reviewing the transaction outputs and fee.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
