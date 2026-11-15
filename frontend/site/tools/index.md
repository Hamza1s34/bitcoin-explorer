# Bitcoin & Crypto Tools — Wallets, Fees & Converters

> Browse crypto tools for local Bitcoin and multi-coin wallet creation, transaction inspection, fee calculations, public addresses, network data and encoding.

40 core tools: local Rust/WASM calculations, local wallet utilities and public mainnet lookup APIs. Multi-coin generation supports selected Bitcoin, Ethereum/EVM, Solana, Litecoin, Dogecoin, Tron and Cosmos mainnet addresses from one shared mnemonic. Brain-wallet key generation runs locally and is unsafe for real funds. Results can be downloaded as unencrypted JSON. [EVM wallet generator](https://qbitcoin.live/tools/evm-wallet-generator/index.md) reuses Ethereum account creation and explains network boundaries.

## Wallets & keys

- [Bitcoin Wallet Generator & Creator](https://qbitcoin.live/tools/bitcoin-wallet-generator/index.md): Create a Bitcoin wallet locally: generate a BIP39 seed phrase and legacy, SegWit or Taproot address on your chosen network.
- [Ethereum Wallet Generator & Creator](https://qbitcoin.live/tools/ethereum-wallet-generator/index.md): Create an Ethereum wallet locally with a BIP39 seed phrase and EIP55 address. Keys stay on your device; Ethereum mainnet account derivation.
- [Litecoin Wallet Generator](https://qbitcoin.live/tools/litecoin-wallet-generator/index.md): Generate a Litecoin mainnet mnemonic and legacy address locally.
- [Dogecoin Wallet Generator](https://qbitcoin.live/tools/dogecoin-wallet-generator/index.md): Generate a Dogecoin mainnet mnemonic and legacy address locally.
- [Multi-Coin Wallet Generator & Creator](https://qbitcoin.live/tools/multi-coin-wallet-generator/index.md): Create selected Bitcoin, Ethereum/EVM, Solana, Litecoin, Dogecoin, Tron and Cosmos wallets locally from one shared BIP39 mnemonic.
- [BIP39 Seed Phrase Generator](https://qbitcoin.live/tools/bip39-seed-phrase-generator/index.md): Generate a 12, 15, 18, 21 or 24 word English BIP39 seed phrase locally with cryptographic randomness. Mnemonics stay on your device.
- [BIP39 Seed Phrase Validator](https://qbitcoin.live/tools/bip39-seed-phrase-validator/index.md): Understand mnemonic word-list and checksum validation.
- [Mnemonic to Seed Converter](https://qbitcoin.live/tools/mnemonic-to-seed/index.md): Learn the distinction between a mnemonic phrase and its derived seed.
- [HD Wallet Derivation Explorer](https://qbitcoin.live/tools/hd-wallet-derivation/index.md): Generate a random seed or derive up to 20 Bitcoin addresses locally from a seed and path.
- [Private Key to Bitcoin Address](https://qbitcoin.live/tools/private-key-to-address/index.md): Understand the relationship between a private key and Bitcoin addresses.
- [WIF Converter](https://qbitcoin.live/tools/wif-converter/index.md): An overview of Bitcoin private-key export encoding.
- [XPUB / XPRV Decoder](https://qbitcoin.live/tools/xpub-xprv-decoder/index.md): Understand extended-key metadata and the risks of sharing it.
- [Bitcoin Paper Wallet Generator](https://qbitcoin.live/tools/bitcoin-paper-wallet-generator/index.md): Generate a Bitcoin paper wallet backup locally with a mnemonic, receiving address and WIF. Printing is manual; read the security limits before use.
- [Brain Wallet Generator](https://qbitcoin.live/tools/brain-wallet-generator/index.md): Derive Bitcoin keys locally using SHA256 or SHA256(RIPEMD160), with compressed and uncompressed public keys, WIF and addresses.

## Transactions & fees

- [Raw Transaction Decoder](https://qbitcoin.live/tools/bitcoin-transaction-decoder/index.md): Learn what a Bitcoin transaction decoder can reveal without broadcasting.
- [Raw Transaction Broadcaster](https://qbitcoin.live/tools/bitcoin-transaction-broadcast/index.md): Understand the explicit review step before broadcasting a signed transaction.
- [TXID Calculator](https://qbitcoin.live/tools/bitcoin-txid-calculator/index.md): Understand transaction identifiers and their distinction from witness identifiers.
- [Bitcoin Transaction Fee Calculator](https://qbitcoin.live/tools/bitcoin-fee-estimator/index.md): Calculate a Bitcoin transaction fee in satoshis from virtual size (vB) and fee rate (sat/vB). Check the explorer for current network estimates.
- [Transaction Size & Weight Calculator](https://qbitcoin.live/tools/bitcoin-transaction-size-calculator/index.md): Understand serialized bytes, transaction weight and virtual bytes.
- [RBF Fee Bump Calculator](https://qbitcoin.live/tools/rbf-calculator/index.md): Learn the review process for increasing a replacement transaction fee.
- [CPFP Fee Calculator](https://qbitcoin.live/tools/cpfp-calculator/index.md): Learn how a child transaction can affect a transaction package’s fee rate.
- [PSBT Decoder](https://qbitcoin.live/tools/psbt-decoder/index.md): Inspect the purpose of a partially signed Bitcoin transaction.
- [PSBT Combiner & Finalizer](https://qbitcoin.live/tools/psbt-combine-finalize/index.md): Understand combining signatures and preparing a transaction for extraction.
- [Bitcoin Script Decoder](https://qbitcoin.live/tools/bitcoin-script-decoder/index.md): Read the role of script bytes and opcodes in Bitcoin spending conditions.
- [Bitcoin Message Sign & Verify](https://qbitcoin.live/tools/bitcoin-message-sign-verify/index.md): Understand the difference between message signing and transaction authorization.

## Addresses & payments

- [Bitcoin Address Generator](https://qbitcoin.live/tools/bitcoin-address-generator/index.md): Generate a Bitcoin receiving address from a public key. Choose legacy, SegWit or Taproot and validate the intended network.
- [UTXO Checker](https://qbitcoin.live/tools/bitcoin-utxo-checker/index.md): Check a Bitcoin mainnet transaction outpoint for an unspent output.
- [Bitcoin Payment URI Generator](https://qbitcoin.live/tools/bitcoin-uri-generator/index.md): Learn how a Bitcoin payment request can include an address and amount.
- [Bitcoin QR Code Generator](https://qbitcoin.live/tools/bitcoin-qr-code-generator/index.md): Create a Bitcoin payment QR code locally from an address, optional BTC amount, label and message. Verify the network and decoded request.
- [Bitcoin Address Validator](https://qbitcoin.live/tools/bitcoin-address-validator/index.md): Learn what address-format validation can and cannot tell you.
- [Bitcoin Balance Checker](https://qbitcoin.live/tools/bitcoin-balance-checker/index.md): Check BTC balances for a public Bitcoin mainnet address. Review confirmed satoshis, pending changes and the source timestamp; open full history in the explorer.

## Network & mining

- [Transaction Confirmation Estimator](https://qbitcoin.live/tools/bitcoin-confirmation-estimator/index.md): Learn why confirmation-time estimates remain uncertain.
- [Bitcoin Mempool Dashboard](https://qbitcoin.live/tools/bitcoin-mempool/index.md): Check Bitcoin mainnet mempool transaction counts and virtual size with a source timestamp. Use the explorer to compare network fee estimates.
- [Difficulty Adjustment Countdown](https://qbitcoin.live/tools/bitcoin-difficulty-adjustment/index.md): Learn how a countdown estimates the next Bitcoin difficulty adjustment.
- [Bitcoin Halving Countdown](https://qbitcoin.live/tools/bitcoin-halving-countdown/index.md): Calculate blocks remaining until the next Bitcoin halving from a supplied block height. View the target height and an estimated duration.
- [Bitcoin Block Reward Calculator](https://qbitcoin.live/tools/bitcoin-block-reward-calculator/index.md): Learn the difference between block subsidy and total miner reward.

## Converters & encoding

- [BTC to Satoshi Converter](https://qbitcoin.live/tools/btc-satoshi-converter/index.md): Convert BTC to satoshis or satoshis to Bitcoin exactly. 1 BTC = 100,000,000 satoshis. Enter a decimal BTC amount or a whole number of sats.
- [BTC to Fiat Calculator](https://qbitcoin.live/tools/bitcoin-price-calculator/index.md): Convert a BTC amount to fiat using a price you supply.
- [Bech32 / Bech32m Encoder Decoder](https://qbitcoin.live/tools/bech32-decoder/index.md): Understand checksummed encoding and Bitcoin witness address context.
- [Base58Check Encoder Decoder](https://qbitcoin.live/tools/base58check-decoder/index.md): Understand Base58Check payloads, version bytes and checksums.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
