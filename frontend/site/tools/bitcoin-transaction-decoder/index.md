# Raw Transaction Decoder

> Learn what a Bitcoin transaction decoder can reveal without broadcasting.

Mode: Runs locally.

## About this tool

Decoding makes transaction inputs, outputs and structure readable. It does not send the transaction, establish its confirmation status, or prove that all signatures and spending conditions are valid.

## How to use this tool

1. Provide serialized transaction hex
2. Inspect inputs and output values
3. Review the decoded structure without broadcasting

## Supported behavior

Use the labeled inputs on the HTML page and review the result.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Raw Transaction Broadcaster](https://qbitcoin.live/tools/bitcoin-transaction-broadcast/index.md)
- [TXID Calculator](https://qbitcoin.live/tools/bitcoin-txid-calculator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
