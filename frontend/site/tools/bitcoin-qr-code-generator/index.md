# Bitcoin QR Code Generator

> Create a Bitcoin payment QR code locally from an address, optional BTC amount, label and message. Verify the network and decoded request.

Mode: Runs locally.

## About this tool

This Bitcoin QR code generator encodes a payment request from a receiving address and optional amount, label and message. A QR code does not verify ownership or make a destination trustworthy. The payer must check the decoded address, network and amount before sending.

## How to use this tool

1. Enter the receiving address and choose its network
2. Add an optional BTC amount, label or message
3. Generate the QR code and test the decoded request before sharing

## Supported behavior

Use the labeled inputs on the HTML page and review the result.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

## Common questions

### Can I turn a Bitcoin address into a QR code?

Yes. Enter a receiving address and its Bitcoin network. The QR code represents a payment request; an optional amount, label and message can be included. Check what your wallet decodes before sharing it.

### Does generating a Bitcoin QR code send a payment?

No. Generating or scanning a request does not send Bitcoin. The payer must review the destination, network and amount and authorize payment in their own wallet.

### Is my private key needed for a payment QR code?

No. Use a public receiving address only. A payment request should never include a seed phrase or private key. Anyone who scans the QR code can read the address and any included label or message.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Payment URI Generator](https://qbitcoin.live/tools/bitcoin-uri-generator/index.md)
- [Bitcoin Address Validator](https://qbitcoin.live/tools/bitcoin-address-validator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
