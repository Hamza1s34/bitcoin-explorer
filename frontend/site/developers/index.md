# Developer Resources & API Status

> Inspect the QBitcoin development stack, current health and readiness endpoints, and the boundary between static pages, app UI and the Rust API.

The current API supports only two health endpoints.

- GET /api/v1/health: HTTP 200 with {"status":"ok"}.
- GET /api/v1/ready: HTTP 200 with {"status":"ready"} when PostgreSQL and Redis respond; otherwise HTTP 503 with {"status":"unavailable"}.

Blockchain, fee, derivation, signing and broadcast APIs do not exist yet. The stack uses static HTML/CSS, lazy React/TypeScript application pages, Rust/Axum, PostgreSQL and Redis. Secrets and API credentials must remain outside browser-readable configuration.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
