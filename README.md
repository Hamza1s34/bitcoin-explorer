# Bitcoin Explorer · QBitcoin

[Website](https://qbitcoin.live) · [MIT license](LICENSE) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

Bitcoin mainnet explorer and local cryptocurrency tools. Plain HTML/CSS, minimal JavaScript, Rust/WASM, PostgreSQL and Redis.

**Wallet/key tools are unaudited. Do not use them with real funds.** Secrets stay on-device; broadcasting requires explicit confirmation.

## Run with Docker

Requires running Docker with Compose v2 and OpenSSL.

```sh
git clone https://github.com/Hamza1s34/bitcoin-explorer.git
cd bitcoin-explorer
./dev
```

Open **http://localhost:8080**. First run creates a private `.env` and builds the stack. Ctrl+C stops it; `./dev stop` stops it from another terminal. Database data persists.

## Frontend only

Requires Node **22.12+ in the 22.x series** and internet access.

```sh
npm --prefix frontend ci
npm --prefix frontend run dev:live
```

Open **http://localhost:5173/bitcoin-explorer/**. This uses the live API at **https://qbitcoin.live**.

## Guides

- [Development, configuration and checks](docs/development.md)
- [Production deployment](docs/deployment.md)
- [Tool/API contracts and WASM builds](backend/TOOLS.md)
- [Architecture](ARCHITECTURE.md) and [agent rules](AGENTS.md)
- [Third-party notices](THIRD_PARTY_NOTICES.md)

## Layout

```text
frontend/site/        Static pages, styles and browser modules
frontend/scripts/     Page and static-build generators
backend/src/          Public Rust API and provider integrations
backend/tools-core/   Public calculations
backend/local-tools/  On-device wallet/key tools
scripts/              WASM build and development checks
```

## Quick checks

```sh
npm --prefix frontend test
npm --prefix frontend run build
cargo test --manifest-path backend/Cargo.toml --locked
```

## License

QBitcoin code and documentation use [MIT](LICENSE). Third-party dependencies and fonts retain their own licenses.
