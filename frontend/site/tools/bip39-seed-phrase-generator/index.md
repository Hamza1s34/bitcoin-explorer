# BIP39 Seed Phrase Generator

> Generate a 12, 15, 18, 21 or 24 word English BIP39 seed phrase locally with cryptographic randomness. Mnemonics stay on your device.

Mode: Runs locally.

## About this tool

BIP39 describes how random entropy and a checksum become a mnemonic. This generator uses cryptographic randomness in local Rust/WASM and keeps the mnemonic on your device. A mnemonic is backup material, not a funded account or a balance check.

## How to use this tool

1. Choose 12, 15, 18, 21 or 24 words
2. Generate securely on your device
3. Record and verify a private offline backup

## Supported behavior

English BIP39 word list. Choose 12, 15, 18, 21 or 24 words.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Common questions

### Can I generate a 12 or 24 word seed phrase?

Yes. The English BIP39 generator supports 12, 15, 18, 21 and 24 words. These lengths encode 128, 160, 192, 224 and 256 bits of random entropy respectively, plus a checksum.

### Does this generate a wallet address or check a balance?

This tool generates a new mnemonic only. Use the Bitcoin wallet generator for an address and derivation path. A newly generated phrase does not create Bitcoin, find a funded wallet or check existing balances.

### Where is my seed phrase stored?

Generation runs on your device. QBitcoin does not upload the phrase or save it in browser storage. Record a private offline backup, protect any downloaded result and clear the page when finished. The tool is unaudited and must not be used with real funds.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Wallet Generator & Creator](https://qbitcoin.live/tools/bitcoin-wallet-generator/index.md)
- [BIP39 Seed Phrase Validator](https://qbitcoin.live/tools/bip39-seed-phrase-validator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
