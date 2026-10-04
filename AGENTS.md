# AGENTS.md

## Purpose

This file defines the rules every coding agent must follow while working on **QBitcoin**.

The project should remain:

- Fast
- Secure
- Minimal
- Bandwidth-efficient
- Resource-efficient
- Maintainable
- Easy to audit
- Correct before clever

These rules apply to frontend, backend, APIs, wallet logic, blockchain integrations, infrastructure, database code, scripts, tests, and deployment changes.

## Mandatory Architecture Compliance

- Read [ARCHITECTURE.md](ARCHITECTURE.md) before starting any task and follow its applicable requirements throughout the work.
- All implementation and technical decisions must conform to the documented architecture.
- If a task requires changing or deviating from the architecture, explain the proposed change, why it is needed, and its impact, then obtain explicit user approval before implementing it or amending `ARCHITECTURE.md`.
- After approval, updating `ARCHITECTURE.md` to reflect the approved architecture change is mandatory and must be completed as part of the same task.
- Before claiming completion, verify that the implementation and `ARCHITECTURE.md` remain consistent.

---

# 1. Never Assume — Verify First

Do not make silent assumptions about:

- Existing architecture
- API behavior
- Blockchain behavior
- Library behavior
- Environment variables
- Database schema
- Network configuration
- Authentication
- Wallet derivation paths
- Supported currencies
- User intent
- Security requirements
- Deployment environment
- Performance constraints

Before changing code:

1. Inspect the relevant existing code.
2. Verify current behavior.
3. Check existing types, schemas, tests, configs, and API contracts.
4. Confirm external protocol/library behavior from authoritative documentation when needed.
5. If something important is still unclear, ask a focused question before implementing it.

Never invent missing requirements.

When multiple implementations are possible and the choice materially affects security, compatibility, performance, UX, data format, or architecture, ask before choosing.

---

# 2. Solve Problems With the Minimum Necessary Code

Prefer the smallest correct change.

Rules:

- Do not rewrite working systems without a clear reason.
- Do not create unnecessary abstractions.
- Do not add libraries for trivial functionality.
- Do not duplicate existing utilities.
- Reuse existing project patterns where they are good.
- Avoid boilerplate that adds no value.
- Avoid speculative features.
- Avoid premature generalization.
- Avoid adding config flags that are not required.
- Avoid creating extra files when a small existing module is the correct place.
- Remove dead code created by your own changes.

Every added line should have a reason to exist.

A smaller patch is preferred when it provides the same correctness, security, readability, and performance.

---

# 3. Performance Is a Core Requirement

Every implementation must consider:

- CPU usage
- Memory usage
- Disk I/O
- Network I/O
- Database load
- API latency
- Browser performance
- Bundle size
- Startup time
- Response size
- Concurrency
- Cacheability

Do not optimize blindly. Measure or reason from the actual hot path.

Prefer:

- O(1) or O(log n) lookups where practical
- Streaming for large payloads
- Pagination for large datasets
- Incremental loading
- Lazy loading
- Code splitting
- Efficient serialization
- Connection reuse
- Batching when it reduces total work
- Caching when correctness allows it
- Indexed database queries
- Precomputation for expensive repeated calculations

Avoid:

- Loading entire datasets when only a subset is needed
- Repeated parsing of the same data
- Repeated API calls for identical information
- N+1 queries
- Large synchronous loops on request paths
- Blocking operations in latency-sensitive code
- Re-rendering unchanged frontend components
- Re-fetching static or slowly changing data

---

# 4. Bandwidth Must Be Treated as Expensive

Avoid unnecessary data transmission.

Rules:

- Request only the fields that are actually needed.
- Do not send large objects when IDs or small summaries are enough.
- Do not repeatedly transmit unchanged data.
- Use pagination for long lists.
- Use compression where appropriate.
- Cache public blockchain/network data when safe.
- Prefer conditional requests when supported.
- Avoid polling when event-driven updates are available.
- If polling is required, use the slowest interval that still satisfies the UX requirement.
- Stop polling when the page/component is not active if appropriate.
- Deduplicate requests.
- Cancel obsolete requests.
- Avoid downloading blockchain data to the client unless the feature requires it.
- Do not include secrets, private keys, seed phrases, or unnecessary sensitive metadata in any request.

For frontend APIs, keep JSON responses as small as reasonably possible.

---

# 5. Optimize for Speed

User-facing actions should feel immediate.

Frontend:

- Minimize JavaScript shipped to the browser.
- Avoid heavy client libraries unless justified.
- Prefer server rendering/static generation where useful.
- Lazy-load expensive components.
- Avoid unnecessary hydration.
- Cache static assets aggressively.
- Use efficient image formats and sizes.
- Avoid layout shifts.
- Avoid blocking the main thread.
- Debounce expensive input-driven operations where appropriate.

Backend:

- Keep hot request paths short.
- Reuse HTTP/database connections.
- Avoid serial network calls when independent requests can safely run concurrently.
- Set reasonable timeouts.
- Handle slow upstream services without blocking the whole system.
- Cache deterministic expensive results.
- Use background jobs only where they are genuinely required.

Do not trade correctness or security for micro-optimizations.

---

# 6. Security Is Mandatory

Security-sensitive code must be treated conservatively.

Never:

- Log seed phrases
- Log private keys
- Log raw wallet secrets
- Send seed phrases to the backend
- Send private keys to analytics
- Store plaintext secrets unnecessarily
- Expose secrets in URLs
- Put secrets in client-readable environment variables
- Commit secrets
- Trust user input
- Trust third-party API responses blindly
- Disable TLS verification
- Build custom cryptography when a well-reviewed standard implementation exists

For wallet functionality:

- Key generation should happen locally on the user's device unless the architecture explicitly requires otherwise.
- Seed phrases and private keys should remain client-side.
- Wallet secrets must never be sent to analytics, logging, error tracking, support tooling, or telemetry.
- Use cryptographically secure randomness.
- Use established Bitcoin standards and audited libraries.
- Validate derivation paths.
- Validate network type before generating or signing.
- Clearly separate mainnet, testnet, signet, and regtest.
- Never auto-broadcast a transaction without explicit user action.
- Show transaction details before signing/broadcasting.
- Treat brain-wallet features as unsafe for real funds and clearly warn users.

For APIs:

- Validate all input.
- Apply rate limiting where abuse is possible.
- Apply authentication and authorization at the server boundary.
- Do not trust client-side permission checks.
- Use least privilege.
- Return minimal error details externally.
- Keep internal stack traces out of production responses.
- Protect mutation endpoints against replay/abuse where relevant.

---

# 7. Use Established Standards

For Bitcoin and wallet functionality, follow established standards where applicable.

Examples include:

- BIP32
- BIP39
- BIP44
- BIP49
- BIP84
- BIP86
- PSBT standards
- Base58Check
- Bech32 / Bech32m
- Standard Bitcoin Script behavior

Do not create proprietary key formats, mnemonic formats, address formats, or derivation rules unless explicitly required.

Before implementing protocol-level behavior, verify the current specification.

---

# 8. External Data Must Be Verified

Do not assume external services are correct, available, fast, or permanent.

For third-party blockchain APIs:

- Validate response shape.
- Handle timeouts.
- Handle rate limits.
- Handle malformed responses.
- Handle temporary unavailability.
- Avoid vendor lock-in where practical.
- Isolate providers behind a small internal interface if multiple providers may be needed.
- Cache suitable public data.
- Do not expose upstream API keys to the browser unless explicitly designed as public credentials.

Prefer authoritative sources for protocol rules.

---

# 9. Error Handling Must Be Explicit

Do not hide errors.

Every failure path should answer:

- What failed?
- Can it be retried?
- Is the failure expected?
- What should the user see?
- What should be logged?
- Could sensitive data appear in the log?
- Could the failure leave inconsistent state?

Rules:

- Fail safely.
- Use clear errors.
- Do not swallow exceptions silently.
- Do not expose internal implementation details to users.
- Do not retry indefinitely.
- Use bounded retries with backoff where appropriate.
- Distinguish user errors from server errors.
- Validate before expensive work.

---

# 10. Database Rules

Before changing database code:

- Inspect the schema.
- Check existing indexes.
- Check query patterns.
- Consider row count and growth.

Rules:

- Avoid full table scans on hot paths.
- Add indexes only when justified by query patterns.
- Avoid N+1 queries.
- Select only required columns.
- Paginate large queries.
- Use transactions where consistency requires them.
- Keep transactions short.
- Avoid storing duplicate derived data unless caching/performance clearly benefits from it.
- Use constraints to enforce invariants where appropriate.
- Make migrations safe and reversible where practical.

---

# 11. Caching Rules

Cache only when correctness allows it.

For each cache, define:

- What is cached?
- Cache key
- TTL
- Invalidation behavior
- Stale-data tolerance
- Failure behavior

Never cache sensitive wallet secrets.

Good cache candidates may include:

- Public blockchain statistics
- Fee estimates
- Exchange rates
- Network metadata
- Static tool metadata
- Frequently requested public API responses

Avoid caching highly dynamic information without understanding freshness requirements.

---

# 12. Frontend Rules

Keep UI code simple.

Rules:

- Prefer semantic HTML.
- Make forms accessible.
- Use proper labels.
- Support keyboard navigation.
- Avoid unnecessary client state.
- Keep component state local unless it truly needs to be global.
- Do not put server state into global client state without a reason.
- Avoid giant components.
- Reuse existing design system/components.
- Avoid unnecessary animations.
- Keep critical wallet/security warnings visible and understandable.

For sensitive pages:

- Avoid third-party scripts where possible.
- Never include secrets in query strings.
- Do not persist seed phrases in localStorage/sessionStorage by default.
- Avoid clipboard access unless user initiated.
- Clear sensitive UI state when appropriate.

---

# 13. API Design Rules

APIs should be predictable and minimal.

Prefer:

- Clear resource names
- Stable response structures
- Small payloads
- Correct HTTP status codes
- Pagination
- Idempotency for operations that may be retried
- Explicit versioning when breaking compatibility is possible

Avoid:

- Returning database rows directly
- Oversized nested payloads
- Unbounded list endpoints
- Ambiguous success responses
- Hidden side effects

---

# 14. Logging and Observability

Log what helps diagnose systems, not everything.

Good logs:

- Request/operation ID
- Error category
- Safe resource identifier
- Duration
- Upstream provider
- Retry count
- Status/result

Never log:

- Seed phrases
- Private keys
- Raw signing material
- Passwords
- Authentication tokens
- Full sensitive request bodies

Avoid noisy logs on high-volume paths.

Metrics are preferred over repeated informational logs for high-frequency events.

---

# 15. Dependency Rules

Before adding a dependency:

1. Check if the project already has equivalent functionality.
2. Check whether a small implementation is safer/smaller.
3. Verify package maintenance.
4. Verify security history.
5. Check bundle/runtime cost.
6. Check license compatibility.
7. Prefer established libraries for cryptography.

Do not install a large dependency for a tiny utility.

Pin or constrain dependency versions according to the project's existing package-management strategy.

---

# 16. Cryptography Rules

Never implement cryptographic primitives from scratch.

Use well-reviewed implementations for:

- Hashing
- ECDSA/Schnorr
- secp256k1
- Randomness
- Mnemonic generation
- Key derivation
- Address encoding
- Transaction signing

Never replace cryptographically secure randomness with:

- `Math.random()`
- timestamps
- predictable IDs
- weak pseudo-random generators

Any cryptography-related modification should receive extra review and tests.

---

# 17. Testing Requirements

Do not consider a change complete just because it compiles.

Test the affected behavior.

Depending on the change, verify:

- Happy path
- Invalid input
- Boundary conditions
- Network failure
- Timeout
- Rate limiting
- Unexpected API response
- Empty state
- Large dataset
- Mainnet/testnet separation
- Wallet derivation vectors
- Transaction parsing
- Security-sensitive failures

Prefer deterministic tests.

For wallet/crypto logic, use published test vectors where available.

---

# 18. Verify Before Claiming Completion

Before saying a task is complete:

1. Re-read the request.
2. Review your diff.
3. Check for unrelated changes.
4. Run relevant tests.
5. Run type checks/lint/build if available and appropriate.
6. Verify the actual user flow where possible.
7. Check security impact.
8. Check performance impact.
9. Check bandwidth/network impact.
10. Confirm no secrets were added.
11. Confirm no debug code remains.

Never claim something works if it was not verified.

If verification is not possible, clearly state what was not verified.

---

# 19. Do Not Make Unrelated Changes

Stay scoped to the request.

Do not:

- Reformat unrelated files
- Rename unrelated symbols
- Upgrade unrelated dependencies
- Change architecture without need
- Refactor unrelated components
- Modify deployment configs without reason

Small, focused diffs are easier to review and safer to deploy.

---

# 20. Preserve Compatibility

Before changing public behavior, consider:

- Existing URLs
- Existing API consumers
- Stored wallet/account data
- Database schema
- Browser compatibility
- Mobile behavior
- Search engine indexed pages
- External integrations

Avoid breaking changes unless explicitly approved.

If a breaking change is required, make it obvious and document migration steps.

---

# 21. SEO and Page Performance

For public QBitcoin pages:

- Each tool should have a dedicated URL.
- Use unique titles and descriptions.
- Avoid duplicate/thin pages.
- Keep Core Web Vitals in mind.
- Minimize client-side rendering where server/static rendering is better.
- Use canonical URLs correctly.
- Keep structured data valid.
- Avoid shipping unnecessary JavaScript to SEO landing pages.
- Keep content useful rather than keyword-stuffed.
- Do not index infinite or low-value explorer URL spaces blindly.
- Ensure internal links are crawlable.

SEO must never justify degraded UX, security, or page speed.

---

# 22. Blockchain Explorer Rules

Explorer pages can involve very large datasets.

Therefore:

- Paginate transaction histories.
- Never fetch unlimited address history.
- Cache immutable block/transaction information where appropriate.
- Avoid repeating identical upstream requests.
- Separate immutable data from rapidly changing confirmation/mempool state.
- Use efficient indexes if self-hosting blockchain data.
- Avoid sending full raw transactions unless the user actually requests them.
- Fetch detailed data lazily where appropriate.

---

# 23. Wallet Architecture Rules

The preferred wallet model is non-custodial.

Default expectations:

- Keys generated locally.
- Secrets remain on-device.
- Backend handles public blockchain/network information only.
- Signing happens locally.
- Broadcasting happens only after explicit user confirmation.
- Sensitive values should disappear from memory/UI when no longer needed where practical.
- Do not silently back up private keys.
- Do not silently sync seed phrases.
- Do not introduce custodial behavior without explicit approval.

If a requested feature conflicts with this model, stop and clarify before implementing.

---

# 24. Questions Should Be Focused

Ask questions only when the answer materially changes implementation.

Good question:

> Should this wallet support Bitcoin mainnet only, or mainnet + testnet + signet?

Bad question:

> What do you want me to do?

Before asking, inspect the repository and available documentation so the question is specific and necessary.

---

# 25. Decision Priority

When trade-offs exist, use this priority:

1. Security
2. Correctness
3. Data integrity
4. User privacy
5. Compatibility
6. Reliability
7. Performance
8. Bandwidth efficiency
9. Maintainability
10. Simplicity
11. Developer convenience

Do not sacrifice a higher priority for a lower priority without explicit approval.

---

# 26. Final Standard

Every implementation should aim to be:

- Correct
- Verified
- Secure
- Minimal
- Fast
- Low-bandwidth
- Low-memory
- Low-CPU
- Easy to understand
- Easy to review
- Easy to maintain

Before adding complexity, ask:

> Is there a smaller, safer, faster way to solve the same problem?

If yes, prefer it.
