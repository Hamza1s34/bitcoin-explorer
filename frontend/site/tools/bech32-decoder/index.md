# Bech32 / Bech32m Encoder Decoder

> Understand checksummed encoding and Bitcoin witness address context.

Mode: Runs locally.

## About this tool

Bech32 and Bech32m have different checksum constants. Correct Bitcoin address handling must also validate the witness version, program length and intended network rather than only decode text.

## Supported behavior

Encode or decode Bitcoin witness addresses with version, checksum and network validation.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
