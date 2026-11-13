# Bitcoin tools

All 40 tool URLs have explicit Rust dispatch contracts in
[tools-core/catalog.json](tools-core/catalog.json). Each entry defines its fields,
execution mode and supported behavior. The existing `btc-to-satoshi` URL remains
an alias for `btc-satoshi-converter`.

## Public API

`GET /api/v1/tools` returns the catalog. The 16 deterministic public calculations
accept `POST /api/v1/tools/<slug>` with a JSON object containing the catalog fields.
Money inputs and outputs use decimal strings; bounded counts and sizes are numbers.
Unknown fields, malformed amounts and unsupported networks are rejected. Public
calculations use a blocking worker so large transaction parsing does not occupy an
async request thread. Inputs are limited to 2,100,000 bytes; hex transactions to
1,000,000 serialized bytes. Transaction detail responses contain at most 25 inputs
and outputs, with an explicit next offset.

```sh
curl --fail http://localhost:8080/api/v1/tools/btc-satoshi-converter \
  -H 'Content-Type: application/json' \
  --data '{"value":"0.00000001","unit":"btc"}'
# {"satoshi":"1","btc":"0.00000001"}
```

These additional POST endpoints use the explorer's shared provider and Redis layer:

| Slug | Input | Behavior |
| --- | --- | --- |
| `bitcoin-balance-checker` | `address`, `network` | Confirmed balance and separate pending delta |
| `bitcoin-mempool` | `network` | Node mempool snapshot and fee recommendations |
| `bitcoin-utxo-checker` | `txid`, `vout`, `network` | One outpoint; includes the provider's mempool view |
| `bitcoin-transaction-broadcast` | Signed `hex`, `network` | Review first, then explicitly authorized submission |

Network lookups and broadcast currently support **Bitcoin mainnet only**. Live fee
recommendations also use `GET /api/v1/tools/fees`. Providers have bounded concurrency,
HTTPS destinations, timeouts, fallback and validated responses. The existing
Redis quota is shared with explorer requests: 120 requests per trusted peer per
minute; forwarded headers are not trusted. Production edge quota policy still
needs review. Missing cache or upstream services fail with small explicit errors.

UTXO snapshots use `qb:explorer:v1:mainnet:tool:utxo:<txid>:<vout>`, expire after
15 seconds and coalesce concurrent misses. They never serve expired snapshots.
Cache failures return 503. `unspent: false` means **spent or unknown**, not proof of
a particular spend. Other live tools reuse the explorer's existing 15-second
overview/address caches. Calculations, secrets and broadcast are never cached.

Broadcast accepts up to 10 inputs and 25 outputs. A request without `confirmed`
returns every output, its script, the TXID and the fee calculated from fresh
unspent-input lookups. It does not submit anything. A second request must include
`confirmed: true`, `reviewed_txid` and `reviewed_fee_sat` matching the current review.
Changed inputs or fees fail safely. Submission uses Bitcoin Core's fee safeguards
and consensus checks. A timeout leaves submission status uncertain: check the
TXID in the explorer before retrying. No verification step sends a real payment.

## Local Rust/WASM

The browser runs public calculations with the smaller `tools-core` WASM module.
Secret-handling tools use the separate `local-tools` crate, which the HTTP server
does **not** depend on. Backend requests to local-only tool paths are rejected
before JSON parsing. Each browser calculation starts a fresh worker, loads WASM
only on demand, and terminates the worker afterward. Clear and page exit remove
input/output state. There is no automatic clipboard, storage, telemetry or API
fallback for local inputs. JavaScript strings and key-library memory cannot offer
guaranteed erasure; zeroization is best effort and worker lifetimes limit exposure.

Supported local behavior:

- English BIP39, 12/15/18/21/24 words, OS/browser cryptographic randomness,
  mnemonic validation and normalized passphrase-to-seed conversion.
- Bitcoin BIP44/49/84/86 address derivation on mainnet, testnet, signet and regtest.
  Testnet/signet share encodings; a key or address cannot independently identify them.
- Mainnet Ethereum BIP44/EIP55, Litecoin BIP44 legacy and Dogecoin BIP44 legacy.
  Multi-coin generation accepts a nonempty `coins` array of up to seven distinct
  values: `bitcoin`, `ethereum`, `solana`, `litecoin`, `dogecoin`, `tron`, `cosmos`.
  One fresh BIP39 mnemonic with no passphrase derives all selected addresses.
  Results contain `{network, mnemonic, wallets, secret, backup_required}`; each
  wallet records its coin, network, address type, address and path. The legacy
  `coin` input retains its single-wallet result shape; mixing `coin` and `coins`
  is rejected. Multi-coin generation is mainnet-only and uses legacy Bitcoin.
  Secp256k1 paths are `m/44'/<coin_type>'/0'/0/0` (coin types 0, 60, 2, 3, 195,
  118). Solana uses SLIP10 Ed25519 at `m/44'/501'/0'/0'` and plain Base58 public
  keys. Tron uses Base58Check of `0x41` plus its Keccak account hash; Cosmos uses
  Bech32 `cosmos` with HASH160 of the compressed secp256k1 public key.
- Private/public key address derivation, WIF conversion, standard extended-key
  metadata and a bounded HD derivation explorer, with a browser CSPRNG button for
  a 32-byte raw seed. HD result exports omit that seed; back it up separately.
  Alternate SLIP132 encodings are
  not accepted by the xpub/xprv decoder.
- Local payment QR codes with a four-module quiet zone; Base58Check encode/decode
  remains local because payloads can contain private keys.
- Legacy Bitcoin signed messages for P2PKH. SegWit/Taproot message schemes are
  explicitly unsupported.
- PSBT v0 base64/hex inspection, combining compatible PSBTs and Miniscript
  finalization/extraction of supported signed policies. This does not sign or
  broadcast. Unknown/unsafe extraction fees and incomplete signatures fail.
- Brain-wallet derivation accepts `phrase`, `hash_algorithm` (`sha256` or
  `ripemd160-sha256`) and an explicit Bitcoin `network`. It hashes 1–1024 exact
  UTF-8 bytes without trimming/normalization. The latter algorithm hashes the raw
  20-byte RIPEMD160 digest, not its hexadecimal text. Results expose private key
  hex and compressed/uncompressed WIF, public keys and P2PKH addresses, with no
  mnemonic conversion or phrase echo. A visible warning prohibits real-fund use.
  Paper-wallet printing remains manual, with printer/backup risk warnings.

Every tool result offers a user-initiated local JSON download with envelope
`{schema_version: 1, tool, result}`. Only result fields are exported, never the
original form inputs. Secret-bearing results are exported unencrypted with a
visible warning. Opaque PSBT result exports also warn because unknown fields and
preimages can contain secrets. Editing, resetting, starting another calculation,
failed calculations and page exit invalidate the export state. Blob URLs are created only on a click and
revoked promptly; there is no automatic persistence or network transmission.

Fees use ceil(vsize × supplied rate). RBF assumes a single conflict with no
descendants and requires a supplied node incremental rate. CPFP gives the package
fee requirement, excluding the child's standalone relay floor. Size is measured
from actual transaction hex. Confirmation duration assumes the 600-second target
spacing, without predicting inclusion. Countdown heights are user supplied. Fiat
conversion uses a supplied price with two decimal units, rounded half up. These
limits appear beside the inputs; none of these estimates guarantees network policy
acceptance, price freshness or a future confirmation time.

These wallet utilities are development code without an independent security audit
and must not be used for real funds. The wallet application remains a preview.

## Build and tests

Generated WASM and its small JavaScript bindings are checked-in static assets.
Ordinary frontend/Docker builds use those assets and do not require a Rust/WASM
compiler inside the frontend image. To regenerate after Rust changes:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
# On macOS, LLVM's clang needs WASM support (Apple clang does not supply it).
sh scripts/build-tools-wasm.sh
npm --prefix frontend run build
```

`WASM_BINDGEN`, `RUSTC`, `CC_wasm32_unknown_unknown` and
`AR_wasm32_unknown_unknown` may select existing build tools. The script finds
rustup's compiler and Homebrew LLVM on macOS, without installing dependencies.

```sh
cargo test --manifest-path backend/tools-core/Cargo.toml --locked
cargo test --manifest-path backend/local-tools/Cargo.toml --locked
cargo test --manifest-path backend/Cargo.toml --locked
npm --prefix frontend test
npm --prefix frontend run test:tools
```

Calculation tests cover precision, monetary bounds, halving boundaries, fee
rounding, changed replacement sizes, malformed encodings and selected networks.
Local tests use the published [BIP39 vectors](https://github.com/trezor/python-mnemonic/blob/master/vectors.json),
[BIP32](https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki),
[BIP84](https://github.com/bitcoin/bips/blob/master/bip-0084.mediawiki) and
[BIP86](https://github.com/bitcoin/bips/blob/master/bip-0086.mediawiki).
Solana key derivation uses the published [SLIP10 Ed25519 vectors](https://github.com/satoshilabs/slips/blob/master/slip-0010.md)
and the [Solana recovery path](https://solana.com/developers/cookbook/wallets/restore-from-mnemonic).
Tron and Cosmos address tests use the [wallet-core Tron vectors](https://github.com/trustwallet/wallet-core/blob/master/tests/chains/Tron/AddressTests.cpp)
and [wallet-core Cosmos vectors](https://github.com/trustwallet/wallet-core/blob/master/tests/chains/Cosmos/AddressTests.cpp),
checked against [Tron address rules](https://developers.tron.network/docs/account)
and [Cosmos SDK public-key hashing](https://github.com/cosmos/cosmos-sdk/blob/main/crypto/keys/secp256k1/secp256k1.go).
Ed25519 uses pinned `ed25519-dalek` 2.2.0 (BSD-3-Clause, Rust 1.81 minimum),
with zeroization enabled and optional randomness, serialization and precomputed
table features disabled to keep the local WASM module small. It uses the v2
key API that fixes [RUSTSEC-2022-0093](https://rustsec.org/advisories/RUSTSEC-2022-0093.html).
Ethereum checksum tests use the published [ERC55 vectors](https://eips.ethereum.org/EIPS/eip-55#test-cases).
Litecoin and Dogecoin prefixes follow their respective [Litecoin Core](https://github.com/litecoin-project/litecoin/blob/master/src/chainparams.cpp) and [Dogecoin Core](https://github.com/dogecoin/dogecoin/blob/master/src/chainparams.cpp) parameters; coin types follow [SLIP44](https://github.com/satoshilabs/slips/blob/master/slip-0044.md).
Message and PSBT tests check failures as well as successful operations. Browser
tests use fixtures for broadcast/network data; they never broadcast real funds.
