# RBF Fee Bump Calculator

> Learn the review process for increasing a replacement transaction fee.

Mode: Runs locally.

## About this tool

Replace-by-fee creates a replacement transaction under applicable node policy. Fee requirements and wallet support matter; an increased fee alone does not guarantee acceptance or confirmation.

## How to use this tool

1. Review the original transaction and wallet support
2. Estimate the replacement fee
3. Inspect outputs before authorizing a replacement

## Supported behavior

Single conflict with no descendants. Relay rate is node-specific. This calculation cannot guarantee replacement acceptance.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Raw Transaction Decoder](https://qbitcoin.live/tools/bitcoin-transaction-decoder/index.md)
- [Raw Transaction Broadcaster](https://qbitcoin.live/tools/bitcoin-transaction-broadcast/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
