# Transaction Confirmation Estimator

> Learn why confirmation-time estimates remain uncertain.

Mode: Runs locally.

## About this tool

This calculator multiplies a supplied confirmation target by the 600-second target block spacing. Block arrival times and incoming transactions vary, so an estimated window is not a guaranteed confirmation time.

## Supported behavior

Expected duration at the 600-second Bitcoin target spacing. This does not predict mempool inclusion or lookup a transaction.

## JSON downloads

Download the displayed result locally as {schema_version: 1, tool, result}. Input fields are excluded. When the result contains secrets, the JSON is unencrypted: keep it private and offline. No download happens automatically.

## Security and privacy

Calculations run locally. Check the network and inputs. Estimates of fees, policy acceptance, prices and future block timing are not guarantees.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
