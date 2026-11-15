# Bitcoin Explorer — Transaction & Address Lookup

> Search Bitcoin transactions, addresses and blocks. Check BTC address balances and confirmations, explore recent blocks, and view network fee estimates.

## Search Bitcoin mainnet

Look up a public mainnet address, transaction ID, block hash or height. Never enter wallet secrets. Try the [Bitcoin genesis block](https://qbitcoin.live/bitcoin-explorer/?block=0).

## Bitcoin transaction lookup

Search a TXID to inspect confirmations, inputs, outputs and available block information. Output totals can include change. Input values and the exact fee are unavailable in the standalone RPC view. The [TXID calculator](https://qbitcoin.live/tools/bitcoin-txid-calculator/index.md) calculates an identifier from raw hex without broadcasting.

## Bitcoin address balance and history

Review confirmed funds, pending changes, received and sent amounts, and paginated confirmed history. An address is not necessarily a whole wallet and does not identify its owner. The [Bitcoin balance checker](https://qbitcoin.live/tools/bitcoin-balance-checker/index.md) provides a quick public address summary.

## Bitcoin block search

Search a height or hash to inspect mining time, confirmations, size, weight and paginated transactions. The dashboard lists ten recent blocks and ten transactions from the latest block.

## Network fees and sources

Block and transaction lookups use PublicNode with Tatum fallback; address summaries and confirmed history use Blockstream Esplora. Market snapshots use CoinMarketCap, CoinLore and Kraken. Data is provider-reported, with source and update time, and may be delayed or unavailable. Reload explicitly for a newer snapshot.

Use the [Bitcoin transaction fee calculator](https://qbitcoin.live/tools/bitcoin-fee-estimator/index.md) for a supplied virtual size and rate. Estimates do not guarantee confirmation. The [BTC to satoshi converter](https://qbitcoin.live/tools/btc-satoshi-converter/index.md) converts Bitcoin units exactly.

## Common questions

### How do I look up a Bitcoin transaction ID?

Paste the 64-character transaction ID, also called a TXID, into the search field. The result shows its confirmation status, inputs, outputs and available block information. A calculated TXID does not mean the transaction has been broadcast.

### Can I check a Bitcoin wallet balance here?

Search a public mainnet address to see its confirmed balance and pending changes. Wallets can use many receiving and change addresses, so a single address balance may not represent the whole wallet. Never enter a seed phrase or private key.

### What does an unconfirmed transaction mean?

An unconfirmed transaction has not been included in a block in the provider’s current view. It may confirm later, be replaced or disappear from that view. A fee estimate cannot guarantee when it will confirm.

### Does this Bitcoin explorer support testnet or signet?

The explorer searches Bitcoin mainnet only. Some local QBitcoin tools support testnet, signet and regtest, with an explicit network selector. Their test-network addresses cannot be looked up in this mainnet explorer.

### How current is the blockchain data?

Results show the provider and snapshot timestamp. Confirmations, balances, prices and fee estimates can change after a lookup. Reload the page when you need a newer snapshot; the explorer does not continuously poll.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
