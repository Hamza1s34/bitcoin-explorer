# Bitcoin QR Payment Generator

> Understand QR codes for sharing a Bitcoin payment request.

Mode: Runs locally.

## About this tool

A QR code represents data such as a payment URI; it does not verify ownership or make a destination trustworthy. The payer must check the decoded address and amount before sending.

## Supported behavior

Use the labeled inputs on the HTML page and review the result.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Sensitive inputs and calculations stay on your device. No secrets are sent to the backend or saved in browser storage. Clear the form and result when finished. These key tools have not received an independent security audit; do not use it with real funds.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
