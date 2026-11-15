# Ethereum Wallet Generator & Creator

> Create an Ethereum wallet locally with a BIP39 seed phrase and EIP55 address. Keys stay on your device; Ethereum mainnet account derivation.

Mode: Runs locally.

## About this tool

Ethereum uses a different address and transaction model. This tool derives an Ethereum mainnet address using BIP44; it does not send transactions.

## How to use this tool

1. Choose an Ethereum network
2. Create a local wallet
3. Verify the address and backup

## Supported behavior

Ethereum mainnet, BIP44 account 0. Local backup required.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Common questions

### How do I create an Ethereum wallet?

Generate an Ethereum mainnet account locally using an English BIP39 mnemonic and BIP44 account 0. The tool returns an EIP55 address and private backup material. It does not send ETH or tokens.

### Is this an ETH wallet creator or an EVM wallet generator?

This tool creates Ethereum account keys. The EVM wallet page explains the account format and why network choice, balances and transaction chain IDs remain separate from creating an address.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Wallet Generator & Creator](https://qbitcoin.live/tools/bitcoin-wallet-generator/index.md)
- [Litecoin Wallet Generator](https://qbitcoin.live/tools/litecoin-wallet-generator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
