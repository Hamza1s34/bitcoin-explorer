# QBitcoin

An initial codebase skeleton following [ARCHITECTURE.md](ARCHITECTURE.md).
All pages use plain HTML and CSS. The explorer adds page-specific native JavaScript.
The Rust API connects to PostgreSQL and Redis. Wallet operations and tool pages remain in development and are not ready for real funds.

## Local frontend development without Docker

Use Node 22.12 or newer in the 22.x series:

```sh
npm --prefix frontend ci
npm --prefix frontend run dev:live
```

Open **http://localhost:5173/bitcoin-explorer/**. This runs the Node/Vite
frontend locally and proxies `/api` to the deployed Rust API at
`https://qbitcoin.live`. It requires internet access and uses live public data;
local backend changes are not included. Press **Ctrl+C** to stop it.
To use a locally running Rust API instead, run `npm --prefix frontend run dev`;
`API_PROXY_TARGET` can select another API origin.

Address lookups show an avatar, full address with copy/QR actions, BTC/USD balance,
summary and 15 confirmed transactions per page. Each transaction expands lazily
into paginated inputs and outputs. The new Rust flow endpoint avoids individual
prevout requests; older deployed APIs use a bounded transaction-API fallback.
The **Check AML** button beside the avatar runs only on click through the new Rust
`POST /api/v1/explorer/addresses/{address}/aml` endpoint and displays a PublicAML
assessment. This new endpoint requires the updated backend; `dev:live` uses
whatever backend version is currently deployed. Missing AML coverage is shown
as unscored, and no AML request runs when opening an address, copying it or
generating its QR code.

Explorer browser tests start their own temporary Node/Vite server and use API
fixtures, so they need neither Docker nor a running API:

```sh
npm --prefix frontend run test:browser
```

## Start the full stack with Docker

Install and start **Docker Desktop**, or Docker Engine with **Compose v2**.
OpenSSL is needed only to generate the initial local password; it is included
on macOS and most Linux systems. You do not need to install Node, Rust,
PostgreSQL or Redis on the host to run the stack.

From this directory, run:

```sh
./dev
```

This command creates a private, Git-ignored `.env` with a random PostgreSQL
password on first use, builds the frontend/backend images, and starts all four
services. PostgreSQL and Redis health checks pass before the backend starts.
The backend connects to both dependencies before opening its HTTP listener.
The first build downloads images and dependencies and can take several minutes.
Backend rebuilds reuse Cargo downloads and compiled dependencies through Docker
BuildKit cache mounts, following [Docker's cache guidance](https://docs.docker.com/build/cache/optimize/).
Cargo validates source and dependency changes before reusing compiled output.
These caches belong to the Docker builder and remain until pruned or evicted;
the first build after this change, switching builders or clearing the cache can
be slow again. The release executable is copied outside the cache mount into
the runtime image.

Open **http://localhost:8080**. All web requests use the same origin:

| URL | Purpose |
| --- | --- |
| `/` | Static homepage |
| `/bitcoin-explorer/` | Live mainnet explorer: search, blocks, transactions and public addresses |
| `/bitcoin-wallet/` | Bitcoin wallet creation guide linking to local generators |
| `/tools/` | Static tool directory |
| `/tools/<tool-name>/` | 40 core tools plus an EVM account workflow: local Rust/WASM and public Rust APIs |
| `/products/`, `/features/`, `/about/`, `/contact/` | Product guides, feature directory and contact information |
| `/features/<feature-name>/` | Dedicated guides for search, wallet creation, transaction inspection, payment requests and conversions |
| `/privacy-policy/`, `/terms/` | Privacy practices and terms of use |
| `/brand-assets/` | Carbon palette, typography and downloadable logo/icon |
| `/sitemap.xml`, `/robots.txt`, `/llms.txt` | Search and machine-readable discovery |
| `/api/v1/health` | API liveness: `{"status":"ok"}` |
| `/api/v1/ready` | PostgreSQL/Redis readiness: HTTP 200 or 503 |

The frontend development server proxies `/api` to the Rust backend. Only the
frontend port is published, bound to the host loopback interface. PostgreSQL,
Redis and the backend are reachable inside the Compose network. Startup can
briefly return a proxy error while the API establishes its connections.

## Stop everything together

Press **Ctrl+C** in the terminal running `./dev`. Compose stops all services,
and the launcher also runs cleanup on exit. If a service process exits, the
other services stop as well. To stop the stack from another terminal:

```sh
./dev stop
```

PostgreSQL data remains in a named Docker volume between runs. Redis is an
ephemeral cache and does not persist its data. Stopping does not delete
PostgreSQL data. Keep the generated `.env`: changing the password alone will
not update credentials inside an existing PostgreSQL volume.

HTML, CSS and native JavaScript edits are mounted into the frontend container and
update during development. After backend, dependency or configuration edits,
stop and rerun `./dev` to rebuild. If startup fails, inspect the service logs
shown in the same terminal; address the error and rerun the command. If port
8080 is busy, stop the other listener before starting this stack.

To reuse already-built images and skip builds entirely:

```sh
docker compose up --no-build --abort-on-container-exit
```

This requires a successful earlier build and uses the existing backend binary,
so backend changes will not take effect until you rebuild with `./dev`.
Frontend HTML, CSS and native JavaScript edits still update through the mounted
site directory. Stop all services afterward with `./dev stop`.

## Production on qbitcoin.live

Use Docker Engine with Compose and host Nginx. `compose.production.yaml` runs
the Rust API, PostgreSQL and Redis with restart policies; only API port 3000
is exposed, on loopback. Nginx serves a copy of `frontend/site` from
`/var/www/qbitcoin.live`, with same-origin API proxying. The development
frontend container is not used. Keep the private `.env` and database volume.

```sh
sudo docker compose -f compose.production.yaml up -d --build
sudo install -d /var/www/qbitcoin.live /var/www/letsencrypt
sudo cp -a frontend/site/. /var/www/qbitcoin.live/
sudo install -m 644 nginx.bootstrap.conf /etc/nginx/sites-available/qbitcoin.live
sudo ln -sfn /etc/nginx/sites-available/qbitcoin.live /etc/nginx/sites-enabled/qbitcoin.live
sudo nginx -t && sudo systemctl reload nginx
```

Cloudflare DNS: A `@` → `193.123.69.197`, CNAME `www` → `qbitcoin.live`,
TTL Auto. Proxying is supported if Cloudflare forwards the HTTP ACME challenge
to this host. Remove conflicting records for these names;
do not publish an AAAA record without a verified public IPv6 address.
Allow inbound TCP 80/443 in the hosting network firewall and host firewall.
Once both names resolve to this host, issue the certificate (replace email):

```sh
sudo certbot certonly --webroot -w /var/www/letsencrypt -d qbitcoin.live -d www.qbitcoin.live --email YOUR_EMAIL --agree-tos --non-interactive
sudo install -m 644 nginx.production.conf /etc/nginx/sites-available/qbitcoin.live
sudo nginx -t && sudo systemctl reload nginx
sudo certbot renew --dry-run
curl -fsS https://qbitcoin.live/api/v1/ready
```

Configure a Certbot deploy hook to reload Nginx after successful renewal.
Use Cloudflare SSL/TLS mode **Full (strict)** after the origin certificate is installed.
Static assets use a one-hour cache because filenames are not hashed. Explorer
queries receive `noindex, follow`. Nginx API limits use the connected peer IP;
proxied visitors share Cloudflare edge IPs. The backend also retains its
existing shared-proxy quota of 120/minute. Forwarded client headers are not trusted.
For updates, rebuild the Compose service and copy the updated static site.

## Layout

```text
frontend/
  site/                 Plain HTML pages and shared CSS; copied unchanged
  tests/                Static page and build contract checks
backend/
  src/
    api/                Health/readiness routes and minimal JSON errors
    bitcoin/            Mainnet address and transaction validation
    explorer/           Public blockchain queries and bounded pagination
    wallet_api/         Reserved public wallet network APIs
    tools/              Public calculations, lookups and explicit broadcast
    cache/              Shared Redis connection with bounded reconnects
    db/                 Bounded PostgreSQL connection pool
    providers/          Validated RPC fallback and address indexing
    security/           HTTP response protections
scripts/                Development lifecycle checks
compose.yaml            Local services; not a production deployment
dev                     One-command start/stop launcher
```

There is no application database schema yet. Add migrations when a feature
actually needs persistent data. Authentication and the wallet application are not implemented. The tool pages implement local key derivation/message signing and an explicitly confirmed broadcaster; see [backend/TOOLS.md](backend/TOOLS.md) for supported behavior, tests and WASM builds.
Explorer RPC uses PublicNode with Tatum fallback. Free Blockstream Esplora supplies
address summaries, confirmed history and recent block summaries (RPC fallback). Amounts are decimal satoshi strings.
The dashboard has ten recent blocks and ten transactions from the latest block.
Search results and entity links open separate detail pages without loading the
market or network overview. Difficulty adjustment is estimated from epoch
block timestamps; average block time uses the available ten-block window.
CoinMarketCap’s official keyless endpoint supplies BTC/USD, circulation, market
cap and volume, with CoinLore as a fallback; Kraken supplies
24 hours of hourly closes (current hour provisional) through
`GET /api/v1/explorer/market`. Each feed is labeled separately.
Transaction outputs decode OP_RETURN pushed bytes with rust-bitcoin and show hex
and readable UTF-8 as plain text. Binary/protocol data stays hex. Script and
payload previews are each capped at 2,048 bytes with an explicit truncation label;
malformed pushes and non-data opcodes show a decoding error.
Explorer pages fetch on navigation or explicit Refresh; there is no background polling.

Explorer cache keys use `qb:explorer:v1:mainnet:` followed by the overview,
height, block hash, transaction ID plus optional block hint, or address plus
history cursor. Network/entity caches expire after 15 seconds; `market:quote` after 60 seconds
and `market:chart` after 300 seconds. Expired entries are not served. Failed requests are not cached, and cache outages return HTTP 503.
Pagination slices the cached block or transaction data. Identical misses are
coalesced in-process; upstream requests share a four-request concurrency limit.
The Redis-backed quota allows 120 requests per 60 seconds per connected peer.
Development proxy users share that peer; production needs a trusted edge policy.

Production hosting must apply `X-Robots-Tag: noindex, follow` to explorer URLs
with a query string, as the development server does. The base explorer remains
indexable with a canonical URL; arbitrary entity views are excluded from the sitemap.

## Checks

For host-based development checks, use Node 22.12 or newer in the 22.x series,
Rust 1.90, and Python 3. These commands do not require running the stack:

```sh
npm --prefix frontend ci
npm --prefix frontend test
npm --prefix frontend run build
cargo fmt --manifest-path backend/Cargo.toml --check
cargo test --manifest-path backend/Cargo.toml --locked
cargo clippy --manifest-path backend/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path backend/tools-core/Cargo.toml --locked
cargo test --manifest-path backend/local-tools/Cargo.toml --locked
python3 -m unittest discover -s scripts -p 'test_*.py'
```

Tool browser tests start their own static server and use local WASM and network fixtures:

```sh
npm --prefix frontend run test:tools
```

Verify the explorer browser UI with API fixtures (no running stack required):

```sh
npm --prefix frontend run test:browser
# Include actual provider-backed browser flows:
EXPLORER_TEST_ORIGIN=http://127.0.0.1:5173 EXPLORER_TEST_LIVE=1 npm --prefix frontend run test:browser
# Isolated Redis + real providers; requires redis-server and network access:
cargo test --manifest-path backend/Cargo.toml --test explorer_live -- --ignored --nocapture
```

These checks use a separate headless Chrome profile. Set `CHROME_BIN` if Chrome
is installed elsewhere, and `EXPLORER_TEST_ORIGIN` for a different local origin.

Verify actual dependency connections:

```sh
curl --fail http://localhost:8080/api/v1/health
curl --fail http://localhost:8080/api/v1/ready
```

The frontend build writes `frontend/dist/`, including untouched static HTML and native JavaScript modules. Production hosting must serve directory indexes and route
`/api` to the backend. Production TLS, trusted proxy rate limiting policy
and deployment hardening still need review before a public launch.

## Configuration and security

| Variable | Used by | Meaning |
| --- | --- | --- |
| `POSTGRES_PASSWORD` | Compose | Generated local PostgreSQL password in `.env` |
| `DATABASE_URL` | Backend | Server-only PostgreSQL connection string |
| `REDIS_URL` | Backend | Server-only Redis connection string |
| `BIND_ADDR` | Backend | Listener address; defaults to `127.0.0.1:3000` outside Docker |
| `API_PROXY_TARGET` | Frontend dev server | Server-only API proxy address |

Compose provides backend/proxy variables automatically. No credentials use
client-readable `VITE_` variables. API startup errors log static categories,
not connection URLs. Liveness only checks the HTTP process; readiness checks
both dependencies concurrently with a two-second deadline.

`.gitignore` and `.dockerignore` exclude local environment files, build output,
caches, logs and common key/credential files. `.env.example` is safe to commit
and contains no password. Ignore rules do not protect secrets in already
tracked files or arbitrarily named files; review changes before committing.

The 59 canonical public pages are indexable, including the 40 core tools and
the EVM account workflow. The original `/tools/btc-to-satoshi/` compatibility
page remains `noindex` and points to the primary converter canonical URL. The
sitemap excludes that duplicate and explorer entity queries. The wallet guide
links to generators; dedicated local tool forms process sensitive inputs on-device.
Seed phrases and private keys must always stay on the
user's device. Read `AGENTS.md` and `ARCHITECTURE.md` before making changes;
architecture changes require explicit user approval.

## Carbon design and static content

The default theme is **QBitcoin Carbon**: charcoal surfaces, off-white text,
Bitcoin orange actions, and 8px card corners. Inter and JetBrains Mono are
locally hosted Latin subsets with `font-display: swap` and bundled OFL notices.
Explorer and interactive tool pages load native JavaScript; local tools load Rust/WASM on demand. There are no analytics, remote fonts or image libraries.
Light mode is a later addition. The logo is a generated transparent bitmap;
the wordmark is live text. Downloads and usage guidance are at `/brand-assets/`.

Edit the shared theme in `frontend/site/assets/site.css`. Marketing content,
the 40-tool catalog, sitemap and Markdown summaries come from
`frontend/scripts/build-site.mjs`. After editing that source, regenerate with:

```sh
npm --prefix frontend run site:build
```

Generated HTML and Markdown are source assets, served directly in
development and copied unchanged into the build. `npm run build` regenerates
them automatically; no generator runs in the browser. Vite discovers existing
static directory indexes at startup. Restart after adding a new route.

The homepage reuses the explorer search form and public-identifier validation.
Its hero uses a CSS grid and gradient background. CSS provides short page-entry
animations, native smooth anchor scrolling and indicators during tool/explorer
requests. The homepage module reveals small sections once as they enter view;
it uses no scroll event loop. Reduced-motion preferences disable the animations
and smooth scrolling, and page content stays visible without JavaScript.
Submitting a query opens `/bitcoin-explorer/?q=...`, which resolves the identifier
and opens its details without fetching an unused overview. Every tool is listed
on the homepage and linked in the grouped shared footer. The wallet guide links
to local generators and shows no sample balances. Local multi-coin generation
supports selecting Bitcoin, Ethereum/EVM, Solana, Litecoin, Dogecoin, Tron and
Cosmos mainnet addresses from one new shared BIP39 mnemonic. Brain wallets offer
SHA256 and SHA256(RIPEMD160) and compressed/uncompressed Bitcoin key
information locally, with a warning against real-fund use. HD derivation can
generate a random 32-byte seed on-device. Tool results can be downloaded locally
as JSON; secret-bearing exports are unencrypted and show a backup warning.
The EVM page reuses the Ethereum mainnet generator; it does not add
other-chain balances or transaction signing. Key tools remain unaudited and must
not be used with real funds. Explorer requests go through the same-origin Rust
API; the browser never contacts upstream providers directly.

`llms.txt` links to concise Markdown versions of the public pages following the
[llms.txt proposal](https://llmstxt.org/). Sitemap generation follows
[Google’s canonical URL guidance](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap).

Stack references: [Vite](https://vite.dev/guide/),
[Axum](https://docs.rs/axum/0.8.9/axum/),
[SQLx](https://docs.rs/sqlx/0.8.6/sqlx/),
[Redis client](https://docs.rs/redis/1.7.1/redis/), and
[Docker Compose lifecycle](https://docs.docker.com/reference/cli/docker/compose/up/).
