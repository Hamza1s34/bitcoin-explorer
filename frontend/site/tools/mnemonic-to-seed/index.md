# Mnemonic to Seed Converter

> Learn the distinction between a mnemonic phrase and its derived seed.

Mode: Runs locally.

## About this tool

BIP39 derives a binary seed from a mnemonic and an optional passphrase. A different passphrase produces a different seed; there is no reliable warning that you entered the wrong passphrase.

## How to use this tool

1. Review the mnemonic standard
2. Derive the seed locally
3. Confirm the intended wallet without exposing either secret

## Supported behavior

English BIP39 with Unicode normalization. The optional passphrase changes the wallet.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Common questions

### Is a BIP39 seed the same as a seed phrase?

No. The mnemonic is a human-readable word sequence. BIP39 derives a binary seed from that mnemonic and an optional passphrase. Both are secret backup material.

### What happens if I enter a different BIP39 passphrase?

A different passphrase produces a different seed. A valid mnemonic checksum cannot tell you that the passphrase matches your intended wallet. Verify recovery information privately; never upload either secret.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Wallet Generator & Creator](https://qbitcoin.live/tools/bitcoin-wallet-generator/index.md)
- [Ethereum Wallet Generator & Creator](https://qbitcoin.live/tools/ethereum-wallet-generator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
