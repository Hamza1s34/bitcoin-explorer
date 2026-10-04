# QBitcoin

An initial codebase skeleton following [ARCHITECTURE.md](ARCHITECTURE.md).
Public pages use plain HTML and CSS; app pages use React and TypeScript.
The Rust API connects to PostgreSQL and Redis. Blockchain tools and wallet
operations are placeholders and are not ready for real funds.

## Start everything with one command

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

Open **http://localhost:8080**. All web requests use the same origin:

| URL | Purpose |
| --- | --- |
| `/` | Static homepage |
| `/bitcoin-explorer/` | Static explorer introduction |
| `/bitcoin-wallet/` | Static wallet introduction |
| `/tools/` | Static tool directory |
| `/tools/<tool-name>/` | 40 planned tool landing pages; no inputs or operations |
| `/brand-assets/` | Carbon palette, typography and downloadable logo/icon |
| `/sitemap.xml`, `/robots.txt`, `/llms.txt` | Search and machine-readable discovery |
| `/app/` | React app preview |
| `/app/explorer/`, `/app/wallet/`, `/app/tools/` | Lazy-loaded app sections |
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

HTML, CSS and app source edits are mounted into the frontend container and
update during development. After backend, dependency or configuration edits,
stop and rerun `./dev` to rebuild. If startup fails, inspect the service logs
shown in the same terminal; address the error and rerun the command. If port
8080 is busy, stop the other listener before starting this stack.

## Layout

```text
frontend/
  site/                 Plain HTML pages and shared CSS; copied unchanged
  app/                  React/TypeScript entries and lazy-loaded pages
  tests/                Static page and build contract checks
backend/
  src/
    api/                Health/readiness routes and minimal JSON errors
    bitcoin/            Reserved Bitcoin protocol utilities
    explorer/           Reserved public blockchain queries
    wallet_api/         Reserved public wallet network APIs
    tools/              Reserved public tool APIs
    cache/              Shared Redis connection with bounded reconnects
    db/                 Bounded PostgreSQL connection pool
    providers/          Reserved upstream integrations
    security/           HTTP response protections
scripts/                Development lifecycle checks
compose.yaml            Local services; not a production deployment
dev                     One-command start/stop launcher
```

There is no application database schema yet. Add migrations when a feature
actually needs persistent data. Upstream blockchain services, authentication,
key derivation, signing and broadcasting are not implemented.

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
python3 -m unittest discover -s scripts -p 'test_*.py'
```

After starting the stack, verify actual dependency connections:

```sh
curl --fail http://localhost:8080/api/v1/health
curl --fail http://localhost:8080/api/v1/ready
```

The frontend build writes `frontend/dist/`, including untouched static HTML and
the app entries. Production hosting must serve directory indexes and route
`/api` to the backend. Production TLS, rate limiting, provider configuration
and deployment hardening still need to be implemented before a public launch.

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

The seven marketing/resource pages are indexable. All 40 planned tool pages,
the original `/tools/btc-to-satoshi/` compatibility page, and React app previews
remain `noindex`. The sitemap contains only the seven indexable canonical URLs;
it excludes unfinished tools and app pages. Wallet pages accept no secrets.
Seed phrases and private keys must always stay on the
user's device. Read `AGENTS.md` and `ARCHITECTURE.md` before making changes;
architecture changes require explicit user approval.

## Carbon design and static content

The default theme is **QBitcoin Carbon**: charcoal surfaces, off-white text,
Bitcoin orange actions, and 8px card corners. Inter and JetBrains Mono are
locally hosted Latin subsets with `font-display: swap` and bundled OFL notices.
There are no marketing-page scripts, analytics, remote fonts or image libraries.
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

The homepage and app previews use clearly labeled sample blockchain rows and
wallet balances. Wallet buttons are disabled, and landing pages do not accept
inputs. Multi-chain tools are roadmap entries, not a claim of chain support.
Tool availability must be reviewed before removing `noindex` and adding a tool
to the sitemap. No provider, wallet or cryptographic functionality was added
by this design work.

`llms.txt` links to concise Markdown versions of the public pages following the
[llms.txt proposal](https://llmstxt.org/). Sitemap generation follows
[Google’s canonical URL guidance](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap).

Stack references: [Vite](https://vite.dev/guide/),
[React lazy loading](https://react.dev/reference/react/lazy),
[Axum](https://docs.rs/axum/0.8.9/axum/),
[SQLx](https://docs.rs/sqlx/0.8.6/sqlx/),
[Redis client](https://docs.rs/redis/1.7.1/redis/), and
[Docker Compose lifecycle](https://docs.docker.com/reference/cli/docker/compose/up/).
