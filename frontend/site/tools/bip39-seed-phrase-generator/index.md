# BIP39 Seed Phrase Generator

> Generate an English BIP39 mnemonic using cryptographic randomness locally.

Mode: Runs locally.

## About this tool

BIP39 describes how random entropy and a checksum become a mnemonic. This generator uses cryptographic randomness in local Rust/WASM and keeps the mnemonic on your device.

## Supported behavior

English BIP39 word list. Choose 12, 15, 18, 21 or 24 words.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
