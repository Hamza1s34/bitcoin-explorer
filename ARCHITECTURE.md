# ARCHITECTURE.md

## QBitcoin Architecture

### 1. Frontend

#### SEO / Marketing Pages
Use **plain HTML + CSS + minimal JavaScript**.

Examples:
- `/`
- `/bitcoin-explorer/`
- `/bitcoin-wallet/`
- `/tools/`
- `/tools/bitcoin-fee-estimator/`
- `/tools/btc-to-satoshi/`
- `/security/`
- `/developers/`

Goals:
- Fully crawlable HTML
- Very small JS payloads
- Fast Core Web Vitals
- Unique SEO content per page
- Static/CDN-cacheable wherever possible

Do not use React. All website pages use plain HTML and CSS.

#### Interactive UI
Use **plain HTML + CSS + minimal JavaScript modules** on the existing public URLs.

- Explorer lives directly at `/bitcoin-explorer/`.
- Wallet lives directly at `/bitcoin-wallet/`.
- Tools live at their dedicated `/tools/*` URLs.
- There is no separate React app or `/app/` route tree.
- Keep essential content and navigation in crawlable HTML.
- Load page-specific JavaScript only for interactions that require it.
- Cancel obsolete API requests and fetch only required fields.
- Paginate large results and do not index arbitrary explorer entity query URLs.

This replaces the React app split, as approved by the user on 2026-10-04.

---

### 2. Backend

Use **Rust**.

Recommended stack:

- Axum — HTTP/API
- Tokio — async runtime
- Serde — serialization
- SQLx — PostgreSQL
- Reqwest — upstream HTTP
- rust-bitcoin — Bitcoin structures/protocol utilities

Start as a **modular monolith**, not microservices.

```text
backend/
  src/
    api/
    bitcoin/
    explorer/
    wallet_api/
    tools/
    cache/
    db/
    providers/
    security/
```

---

### 3. Database

Use **PostgreSQL**.

Store only application data that needs persistence.

Examples:
- users
- preferences
- saved public addresses
- API keys
- rate-limit/account metadata
- cached/indexed metadata when justified

Rules:
- never store seed phrases or private keys
- use proper indexes
- avoid N+1 queries
- select only required columns
- paginate large datasets
- keep transactions short
- use connection pooling

---

### 4. Redis

Use **Redis** for fast temporary/cache data.

Good candidates:
- fee estimates
- BTC/network statistics
- exchange rates
- mempool summaries
- frequently requested public explorer responses
- API rate-limit counters
- short-lived sessions where appropriate

Every cache must have:
- clear cache key
- TTL
- invalidation policy
- stale-data policy

Never cache wallet secrets.

---

### 5. Bitcoin / Blockchain Layer

Preferred data flow:

```text
HTML / Minimal JavaScript
        |
        v
     Rust API
        |
   +----+----+
   |         |
 Redis    PostgreSQL
   |
   v
Bitcoin Core / Esplora / Electrum / trusted providers
```

Prefer self-hosted Bitcoin infrastructure as the project grows.

The initial mainnet explorer uses `https://bitcoin-rpc.publicnode.com` as its
primary read-only Bitcoin Core RPC and `https://bitcoin-mainnet.gateway.tatum.io`
as its fallback. Free Blockstream Esplora indexing supplies public address
balances, paginated confirmed address history and one bounded ten-block summary
response (with RPC fallback). All provider requests go
through the Rust backend; no wallet secrets or RPC credentials reach the browser.

Address lookup displays 15 confirmed transactions per page while preserving the
existing 25-item API contract. Its next cursor is the last displayed transaction.
Expanded rows request paginated input/output details through Rust from Blockstream
Esplora; these public snapshots use `tx-flow:{txid}` under the existing mainnet
Redis prefix, expire after 15 seconds and never serve expired or failed loads.
The frontend supports older deployed APIs by resolving only displayed previous
outputs through the Rust transaction API, with four concurrent requests and a
document-scoped, 64-entry cache of immutable output pages.

As requested on 2026-11-14, address cards provide an explicit **Check AML** action.
Only that action calls the Rust `POST /api/v1/explorer/addresses/{address}/aml`
endpoint, which validates a Bitcoin mainnet public address before querying the
keyless PublicAML `https://intelapi.publicaml.org/v2/enrich` API. No automatic
checks, polling, retries or AML caching occur. Responses are bounded to 128 KiB,
validated and reduced to a score, risk level, attribution, funding/risk sources
and at most five counterparties. Missing coverage remains unscored. Provider
requests have a 20-second deadline and one separate concurrency slot, so a slow
AML check cannot consume blockchain RPC slots. The UI identifies PublicAML as
the source and explains its limited coverage; no wallet secrets are involved.

The explorer market endpoint uses the official keyless CoinMarketCap BTC/USD quote endpoint,
with CoinLore as a bounded fallback, and Kraken
BTC/USD hourly candles. These fixed public HTTPS feeds receive no user search
identifiers. Rust validates and bounds their responses; Redis caches quotes for
60 seconds and at most 25 chart points for 300 seconds. Expired data is not served,
failed loads are not cached, and either feed can fail without hiding available
network data. There is no background market polling.

Immutable blockchain data may be cached aggressively after confirmation where safe.

Dynamic data such as:
- mempool state
- confirmations
- fee estimates
- prices

should use shorter TTLs.

---

### 6. Wallet Security

QBitcoin should be **non-custodial**.

Seed phrases and private keys must:

- be generated client-side
- remain on the user's device
- never reach the Rust backend
- never appear in analytics
- never appear in logs
- never be stored in PostgreSQL or Redis

Signing should happen locally.

Backend should only receive public information or an already signed transaction for broadcast.

For sensitive wallet logic, prefer audited libraries and Rust/WASM where useful.

---

### 7. API Optimization

All APIs should be minimal and bandwidth-efficient.

Rules:
- return only required fields
- paginate large responses
- compress responses
- reuse HTTP connections
- set strict upstream timeouts
- deduplicate identical requests
- cache safe public data
- use ETag / conditional requests where useful
- avoid repeated polling
- cancel abandoned client requests
- batch independent lookups where it reduces network overhead

Avoid sending full raw blockchain data unless the UI explicitly needs it.

---

### 8. Performance

Priority:

1. Security
2. Correctness
3. Reliability
4. Speed
5. Bandwidth efficiency
6. CPU/RAM efficiency

Targets:
- static HTML served directly from CDN/cache
- no JavaScript on content-only pages; minimal page-specific modules for explorer/wallet/tools
- fast Rust API responses
- PostgreSQL queries backed by appropriate indexes
- Redis used for hot public data
- no unnecessary server-to-server calls
- no unnecessary client-to-server calls
- no microservices until scale proves they are needed

---

### 9. Deployment

Suggested initial deployment:

```text
Cloudflare/CDN
     |
     +--> Static HTML/CSS/JS
     |
     +--> Page-specific JavaScript
     |
     v
Nginx / Caddy
     |
     v
Rust API
  |      |
Redis  PostgreSQL
  |
Bitcoin infrastructure
```

Use:
- HTTPS only
- compression
- CDN caching for static assets
- long cache headers for hashed assets
- rate limiting
- request size limits
- secure headers
- health checks
- structured metrics/logging without sensitive data

---

## Core Rule

**HTML and CSS for every page. Minimal JavaScript for interactions on the same URLs. Rust for backend. PostgreSQL for durable data. Redis for hot temporary data. Wallet secrets stay entirely client-side.**

Prefer the smallest, fastest, safest implementation that solves the requirement correctly.
