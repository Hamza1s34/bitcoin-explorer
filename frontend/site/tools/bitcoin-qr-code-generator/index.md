# Bitcoin QR Payment Generator — Overview

> Understand QR codes for sharing a Bitcoin payment request.

Status: planned; no inputs accepted and no operations implemented.

## Purpose

A QR code represents data such as a payment URI; it does not verify ownership or make a destination trustworthy. The payer must check the decoded address and amount before sending.

## Planned workflow

1. Prepare a receiving address or payment URI.
2. Create a QR representation.
3. Test the decoded request before sharing.

## Security and privacy

Review the network and input type before use. Public blockchain data can still expose financial activity. Never include private keys or seed phrases in a lookup.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
