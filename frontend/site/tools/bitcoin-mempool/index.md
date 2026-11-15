# Bitcoin Mempool Dashboard

> Check Bitcoin mainnet mempool transaction counts and virtual size with a source timestamp. Use the explorer to compare network fee estimates.

Mode: Public network data.

## About this tool

A mempool is a node’s view of unconfirmed transactions. Different nodes can have different views. This lookup reports the mainnet transaction count and total virtual size; the explorer provides separate network fee estimates.

## How to use this tool

1. Look up the Bitcoin mainnet mempool summary
2. Review transaction count and virtual size
3. Check the source and update time before comparing fee estimates

## Supported behavior

Use the labeled inputs on the HTML page and review the result.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Public blockchain lookups are shared with data providers. Results show their network, source and timestamp. Broadcast requires a separate explicit action after reviewing the transaction outputs and fee.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Transaction Fee Calculator](https://qbitcoin.live/tools/bitcoin-fee-estimator/index.md)
- [Transaction Confirmation Estimator](https://qbitcoin.live/tools/bitcoin-confirmation-estimator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
