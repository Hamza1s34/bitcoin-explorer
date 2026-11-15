# Bitcoin Balance Checker

> Check BTC balances for a public Bitcoin mainnet address. Review confirmed satoshis, pending changes and the source timestamp; open full history in the explorer.

Mode: Public network data.

## About this tool

This BTC balance checker looks up one public Bitcoin mainnet address. The confirmed balance comes from confirmed activity; the unconfirmed delta shows pending changes and can be negative. A wallet may use many addresses, so one address is not a whole wallet balance. Public lookups can disclose interest in an address to a data provider.

## How to use this tool

1. Enter a public Bitcoin mainnet address
2. Look up its confirmed balance and pending changes
3. Open the explorer for transaction history and check the snapshot timestamp

## Supported behavior

Use the labeled inputs on the HTML page and review the result.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Public blockchain lookups are shared with data providers. Results show their network, source and timestamp. Broadcast requires a separate explicit action after reviewing the transaction outputs and fee.

## Common questions

### How do I check a BTC address balance?

Enter one public Bitcoin mainnet address and select Look up. Review the confirmed balance, unconfirmed delta, network, source and timestamp. The Bitcoin explorer adds confirmed transaction history for the same address.

### Why can the pending balance change be negative?

An unconfirmed transaction can spend confirmed funds. The pending delta records that change separately; it is not added to the confirmed balance until the provider reports the updated chain state.

### Can I check an entire wallet with a seed phrase or private key?

No. This tool accepts public mainnet addresses only. A wallet can use multiple receiving and change addresses. Never submit a seed phrase, private key or extended private key to a balance checker or explorer.

### Does a valid address prove ownership or contain funds?

No. Address-format validity does not prove ownership or a positive balance. Network data is a provider snapshot and may change after a lookup.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Address Validator](https://qbitcoin.live/tools/bitcoin-address-validator/index.md)
- [UTXO Checker](https://qbitcoin.live/tools/bitcoin-utxo-checker/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
