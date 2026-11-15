# Brain Wallet Generator

> Derive Bitcoin keys locally using SHA256 or SHA256(RIPEMD160), with compressed and uncompressed public keys, WIF and addresses.

Mode: Runs locally.

## About this tool

The tool hashes exact UTF-8 phrase bytes, without trimming or normalization. Choose SHA256(phrase), or SHA256 of the raw 20-byte RIPEMD160(phrase) digest. The result includes private key hex and both compressed and uncompressed WIF, public keys and P2PKH addresses. It does not convert the key to a BIP39 mnemonic. Human-chosen phrases can be guessed and searched automatically; neither hash option is safe for real funds.

## How to use this tool

1. Read the warning and use a public test phrase
2. Choose the hash algorithm and Bitcoin network
3. Inspect both key forms and download the local JSON result

## Supported behavior

Brain wallets are unsafe for real funds. Hashes exact UTF-8 bytes, including spaces and case. Neither algorithm protects a weak phrase.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Common questions

### Which hashing algorithms are available?

SHA256 of the exact UTF-8 phrase, or SHA256 of the raw RIPEMD160 digest of that phrase. Spaces, case and Unicode byte differences produce different keys.

### What key information is shown?

Private key hex plus compressed and uncompressed WIF, public keys and Bitcoin legacy addresses for the chosen network. No BIP39 mnemonic is created from the key. The entered phrase is excluded from result JSON.

### Is a brain wallet safe for real funds?

No. Human-chosen phrases can be guessed, and fast hashing does not make them safe. Use only public test phrases without real funds.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Wallet Generator & Creator](https://qbitcoin.live/tools/bitcoin-wallet-generator/index.md)
- [Ethereum Wallet Generator & Creator](https://qbitcoin.live/tools/ethereum-wallet-generator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
