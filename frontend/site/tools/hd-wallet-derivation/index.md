# HD Wallet Derivation Explorer

> Generate a random seed or derive up to 20 Bitcoin addresses locally from a seed and path.

Mode: Runs locally.

## About this tool

Hierarchical deterministic wallets organize keys in a tree. Generate random seed creates 32 bytes locally with browser cryptographic randomness, or supply a 16–64 byte hexadecimal seed. Network, account, address type and derivation path all matter for recovery. The result JSON contains public addresses and an xpub; it excludes the input seed, which must be backed up separately. A raw seed is different from a BIP39 mnemonic.

## How to use this tool

1. Generate or enter a seed and save it privately
2. Select the network and review the derivation path
3. Inspect and download the derived public result

## Supported behavior

Derive up to 20 addresses from a parent path. Seed must contain 16–64 bytes.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Wallet Generator & Creator](https://qbitcoin.live/tools/bitcoin-wallet-generator/index.md)
- [Ethereum Wallet Generator & Creator](https://qbitcoin.live/tools/ethereum-wallet-generator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
