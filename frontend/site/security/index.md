# Security & Privacy — Clear Boundaries

> Read QBitcoin’s non-custodial security architecture, current development limits, public-data privacy considerations and wallet-secret handling rules.

QBitcoin is a development preview with no independent security audit. It is not suitable for real funds.

The architecture requires on-device key generation and signing. No seed phrases or private keys may reach the backend, telemetry, logs, PostgreSQL or Redis. Broadcast must be explicitly authorized after transaction review. Public address and extended-public-key data can have privacy implications. Marketing pages have no analytics, external scripts or secret-entry forms; fonts are local. Production hardening and cryptographic review are future work.

[Security model](https://qbitcoin.live/security/index.md) · [QBitcoin home](https://qbitcoin.live/index.md)
