# Bitcoin Fee Estimator

> Calculate Bitcoin transaction fees from virtual size and a fee rate in sat/vB. Review the resulting fee in satoshis.

Mode: Runs locally.

## About this tool

Bitcoin transaction fees depend on virtual size and your selected fee rate. This calculator uses the values you supply. Check the explorer for network fee estimates; neither calculation nor a network estimate guarantees inclusion in a particular block.

## Supported behavior

Ceiling of vsize × fee rate. Enter a fee rate explicitly; network recommendations are available separately.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
