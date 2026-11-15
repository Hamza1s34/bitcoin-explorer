# Bitcoin Paper Wallet Generator

> Generate a Bitcoin paper wallet backup locally with a mnemonic, receiving address and WIF. Printing is manual; read the security limits before use.

Mode: Runs locally.

## About this tool

A paper wallet places sensitive key material on a physical medium. This tool creates a mnemonic, receiving address and WIF locally; it does not print or save them automatically. Printers, compromised computers, loss and incorrect spending workflows can all undermine a backup.

## How to use this tool

1. Review the risks and choose the network and address type
2. Generate the backup locally
3. Protect any physical backup from copying and damage

## Supported behavior

Creates a local mnemonic, receiving address and WIF. Printing is manual; printers may retain secrets.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Common questions

### What does this paper wallet generator produce?

A local mnemonic, receiving address and WIF for the selected Bitcoin network. Choose a legacy or native SegWit address. Testnet is the default. Printing is manual; the tool does not silently print, save or back up the result.

### Is printing a Bitcoin wallet a secure backup?

Printing is not a security guarantee. Printers can retain jobs, copies can expose keys and damaged paper can make a backup unusable. These key tools are unaudited and must not be used with real funds.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Wallet Generator & Creator](https://qbitcoin.live/tools/bitcoin-wallet-generator/index.md)
- [BIP39 Seed Phrase Generator](https://qbitcoin.live/tools/bip39-seed-phrase-generator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
