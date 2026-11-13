# Bitcoin Paper Wallet Generator

> Learn the limitations of printing a Bitcoin key backup.

Mode: Runs locally.

## About this tool

A paper wallet places sensitive key material on a physical medium. Printers, compromised computers, loss and incorrect spending workflows can all undermine it; printing is not a security guarantee.

## Supported behavior

Creates a local mnemonic, receiving address and WIF. Printing is manual; printers may retain secrets.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
