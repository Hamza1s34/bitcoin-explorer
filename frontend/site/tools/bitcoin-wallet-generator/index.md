# Bitcoin Wallet Generator & Creator

> Create a Bitcoin wallet locally: generate a BIP39 seed phrase and legacy, SegWit or Taproot address on your chosen network.

Mode: Runs locally.

## About this tool

A Bitcoin wallet manages keys and the addresses derived from them. Generation stays on your device, with an explicit network, address type and standard derivation path.

## How to use this tool

1. Choose the Bitcoin network
2. Generate keys locally
3. Verify your backup before receiving funds

## Supported behavior

Use the labeled inputs on the HTML page and review the result.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Common questions

### How do I create a Bitcoin wallet?

Choose mainnet, testnet, signet or regtest and an address type, then generate locally. The default is testnet. The result includes a mnemonic, receiving address and derivation information; keep all secret output private.

### Is a Bitcoin wallet creator different from a generator?

Here, both describe creating new keys and a receiving address. The tool does not provide portfolio management, transaction signing or automatic backups.

### Can I generate SegWit and Taproot wallets?

Yes. Choose native SegWit P2WPKH, nested SegWit P2SH-P2WPKH, Taproot P2TR or legacy P2PKH. The network and address type determine the standard derivation path.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [BIP39 Seed Phrase Generator](https://qbitcoin.live/tools/bip39-seed-phrase-generator/index.md)
- [HD Wallet Derivation Explorer](https://qbitcoin.live/tools/hd-wallet-derivation/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
