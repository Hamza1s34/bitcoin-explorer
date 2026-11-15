# Bitcoin Transaction Fee Calculator

> Calculate a Bitcoin transaction fee in satoshis from virtual size (vB) and fee rate (sat/vB). Check the explorer for current network estimates.

Mode: Runs locally.

## About this tool

Bitcoin transaction fees depend on virtual size and your selected fee rate, rather than the BTC amount sent. This fee calculator multiplies the values you supply and rounds up to a whole satoshi. A network estimate is a suggested rate, not a promise of inclusion in a particular block.

## How to use this tool

1. Enter the transaction’s virtual size in vB
2. Enter a fee rate in sat/vB
3. Calculate and review the total fee in satoshis

## Examples

| Virtual size | Fee rate | Total fee |
| --- | --- | --- |
| 140 vB | 1.5 sat/vB | 210 satoshis |
| 200 vB | 5 sat/vB | 1,000 satoshis |
| 141 vB | 1.125 sat/vB | 159 satoshis |

Illustrative rates, not live recommendations. Total fee is rounded up to a whole satoshi.

## Supported behavior

Ceiling of vsize × fee rate. Enter a fee rate explicitly; network recommendations are available separately.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Common questions

### How is a Bitcoin transaction fee calculated?

Total fee in satoshis = virtual size in vB × fee rate in sat/vB, rounded up to a whole satoshi. For example, 140 vB at 1.5 sat/vB costs 210 satoshis. The BTC amount sent does not determine the fee.

### Does this fee estimator fetch live fee rates?

No. Enter the fee rate yourself. The Bitcoin explorer shows separate network fee estimates with source timestamps. Suggested rates can change and do not guarantee a confirmation time.

### Should I enter bytes or virtual bytes?

Enter virtual size, measured in vB. Serialized bytes and transaction weight are different measurements, especially for witness transactions. The transaction size calculator reads raw transaction hex and reports its virtual size.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Transaction Size & Weight Calculator](https://qbitcoin.live/tools/bitcoin-transaction-size-calculator/index.md)
- [RBF Fee Bump Calculator](https://qbitcoin.live/tools/rbf-calculator/index.md)
- [CPFP Fee Calculator](https://qbitcoin.live/tools/cpfp-calculator/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
