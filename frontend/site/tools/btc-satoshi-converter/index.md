# BTC to Satoshi Converter

> Convert BTC to satoshis or satoshis to Bitcoin exactly. 1 BTC = 100,000,000 satoshis. Enter a decimal BTC amount or a whole number of sats.

Mode: Runs locally.

## About this tool

A satoshi, often shortened to sat, is Bitcoin’s smallest on-chain denomination. One BTC equals 100,000,000 satoshis. This converter uses exact decimal parsing and integer arithmetic, so supported amounts retain their precision without floating-point rounding.

## How to use this tool

1. Choose BTC or satoshis as the input unit
2. Enter BTC with up to eight decimal places or a whole number of satoshis
3. Convert and review both representations of the same amount

## Examples

| BTC | Satoshis |
| --- | --- |
| 1 | 100,000,000 |
| 0.1 | 10,000,000 |
| 0.001 | 100,000 |
| 0.00000001 | 1 |

Exact Bitcoin unit conversions. These values do not depend on the market price.

## Supported behavior

Use the labeled inputs on the HTML page and review the result.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Common questions

### How many satoshis are in one Bitcoin?

One Bitcoin equals exactly 100,000,000 satoshis. Multiply BTC by 100,000,000 to obtain sats, or divide sats by 100,000,000 to obtain BTC.

### How much is 0.1 BTC in satoshis?

0.1 BTC equals 10,000,000 satoshis. 0.001 BTC equals 100,000 satoshis, and one satoshi equals 0.00000001 BTC.

### Can I convert fractions of a satoshi?

This on-chain unit converter accepts BTC with at most eight decimal places and whole-number satoshis. It rejects amounts that cannot be represented as a whole satoshi instead of silently rounding them.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [BTC to Fiat Calculator](https://qbitcoin.live/tools/bitcoin-price-calculator/index.md)
- [Bitcoin Block Reward Calculator](https://qbitcoin.live/tools/bitcoin-block-reward-calculator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
