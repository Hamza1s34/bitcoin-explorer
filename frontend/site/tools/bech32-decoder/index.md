# Bech32 / Bech32m Encoder Decoder

> Understand checksummed encoding and Bitcoin witness address context.

Mode: Runs locally.

## About this tool

Bech32 and Bech32m have different checksum constants. Correct Bitcoin address handling must also validate the witness version, program length and intended network rather than only decode text.

## How to use this tool

1. Choose the intended encoding operation
2. Inspect the prefix and payload
3. Check witness and network rules for Bitcoin addresses

## Supported behavior

Encode or decode Bitcoin witness addresses with version, checksum and network validation.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [BTC to Satoshi Converter](https://qbitcoin.live/tools/btc-satoshi-converter/index.md)
- [BTC to Fiat Calculator](https://qbitcoin.live/tools/bitcoin-price-calculator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
