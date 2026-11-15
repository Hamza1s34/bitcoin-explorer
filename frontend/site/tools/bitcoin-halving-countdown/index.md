# Bitcoin Halving Countdown

> Calculate blocks remaining until the next Bitcoin halving from a supplied block height. View the target height and an estimated duration.

Mode: Runs locally.

## About this tool

Bitcoin’s subsidy halving is based on block height, not a fixed calendar date. This calculator uses the current height you enter to find the next halving height, remaining blocks and estimated duration. It does not fetch the live chain height or predict an exact date.

## How to use this tool

1. Enter the current block height and choose its network
2. Calculate the next halving height and remaining blocks
3. Read the duration as an estimate based on ten-minute target block spacing

## Supported behavior

Projection from the supplied current height; future block times vary.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

## Common questions

### When is the next Bitcoin halving?

On mainnet, subsidy halvings occur every 210,000 blocks. The halving after block 840,000 is at block 1,050,000. Enter the latest mainnet height to calculate the next target and remaining blocks; there is no fixed calendar date.

### Is this a live Bitcoin halving timer?

The calculator uses the block height you supply. Estimated duration equals remaining blocks × 600 seconds. Actual blocks arrive at variable intervals, so update the height and treat the duration as a projection.

### Is a subsidy halving the same as a difficulty adjustment?

No. Mainnet difficulty adjusts every 2,016 blocks, while the subsidy halves every 210,000 blocks. Regtest uses a 150-block halving interval and disables normal difficulty retargeting. Choose the intended network before calculating.

## Related tools

- [Bitcoin explorer](https://qbitcoin.live/bitcoin-explorer/index.md): Public mainnet addresses, transaction IDs and blocks only. Never enter wallet secrets.
- [Bitcoin Block Reward Calculator](https://qbitcoin.live/tools/bitcoin-block-reward-calculator/index.md)
- [Difficulty Adjustment Countdown](https://qbitcoin.live/tools/bitcoin-difficulty-adjustment/index.md)

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
