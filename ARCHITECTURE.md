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

Do not use React for pages whose main purpose is SEO/content.

#### App UI
Use **React + TypeScript** for interactive pages that do not need search indexing.

Examples:
- `/app/explorer`
- `/app/wallet`
- `/app/tools/*`
- dashboards and advanced interactive views

These pages may use `noindex` where appropriate.

Keep React bundles small:
- route-based code splitting
- lazy-load expensive components
- avoid unnecessary dependencies
- avoid unnecessary re-renders
- cancel obsolete API requests
- fetch only required fields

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
React / Static Pages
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
- static SEO pages served directly from CDN/cache
- minimal JavaScript on marketing pages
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
     +--> React App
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

**Static HTML for SEO. React for application UI. Rust for backend. PostgreSQL for durable data. Redis for hot temporary data. Wallet secrets stay entirely client-side.**

Prefer the smallest, fastest, safest implementation that solves the requirement correctly.
