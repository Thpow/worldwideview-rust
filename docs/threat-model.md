# Threat Model and Trust Boundaries

This document is the durable threat model for the `worldwideview-rust` server.
It satisfies the parity-plan gate "Threat model and trust-boundary
documentation" and gives every hardening change a shared vocabulary. It
describes the system **as built today** — controls that exist are listed with
their enforcement points; controls that are planned but not implemented are
listed as open gaps, not implied.

Scope: the `wwv-server` Axum process, its ingestion pipeline (`wwv-ingest`),
persistence (`wwv-persistence`), broker runtime (`wwv-broker`), the browser
globe shell it serves, and the external services it talks to. The WASM/JS
browser boundary is covered at the level of the host contract; rendering
internals follow
[`architecture/decisions/adr-0001-rust-wasm-browser-boundary.md`](architecture/decisions/adr-0001-rust-wasm-browser-boundary.md).

## Deployment editions

`resolve_server_edition()` (`crates/wwv-server/src/routes.rs`) selects one of
three trust postures from `WWV_EDITION` / `NEXT_PUBLIC_WWV_EDITION`:

- **local** (default) — single-operator instance, binds `127.0.0.1:8080` by
  default, permissive fallbacks (e.g. `BETTER_AUTH_SECRET` may double as the
  API-key signing key).
- **demo** — public demo; most session requirements are bypassed by the demo
  edition check (e.g. `require_user` in `camera_proxy_routes.rs`), and an admin
  gate (`x-wwv-admin-secret` / demo admin session) protects elevated surfaces.
- **cloud** — multi-tenant; subdomain tenant gating, workspace lock/suspension
  redirects, distinct `API_KEY_HMAC_SECRET` required.

Anything written here about "authenticated" surfaces means session-cookie auth
in cloud/local editions; in demo mode several of those same routes are
intentionally reachable without a session.

## Assets

Server-held secrets (must never reach logs, responses, browser code, or
upstream services other than their intended peer):

| Asset | Source of truth | Consumed by |
|---|---|---|
| `BETTER_AUTH_SECRET` | env | session-token signing, trusted-origin checks |
| `API_KEY_HMAC_SECRET` | env | personal API-key HMAC signing (`ApiKeySigner`) |
| `ENCRYPTION_MASTER_KEY` | env | AES-256-GCM/PBKDF2 credential encryption at rest |
| `CROSS_SERVICE_SECRET` | env | cross-service HMAC signature verification |
| `DATABASE_URL` | env | Postgres connection (embeds credentials) |
| `REDIS_URL` | env | Redis connection (may embed credentials) |
| `MARKETPLACE_API_KEY` | DB (`marketplace_credentials`, encrypted) | ticket exchange, marketplace calls |
| `GLITCHTIP_SECRET_KEY` | env | Sentry envelope DSN composition |
| `FEEDBACK_WEBHOOK_URL` | env | feedback forwarding (webhook URLs are bearer-capable) |
| `OPENWEATHERMAP_API_KEY`, `GOOGLE_MAPS_API_KEY`, `WSDOT_API_KEY` | env | keyed upstream proxies |
| `WWV_DEMO_ADMIN_SECRET`, `WWV_ADMIN_PASSWORD`, `ADMIN_PASSWORD` | env | demo-admin seeding/gating |
| Data-source auth vars (e.g. `WWV_NASA_FIRMS_KEY`, `WWV_OPENAQ_API_KEY`) | env, referenced by manifests | injected into upstream feed requests |
| Session tokens, verification/invitation tokens, plugin tickets | generated at runtime | cookies, query params, WS first-message auth |
| User PII (email, hashed passwords, favorites, organizations) | Postgres | auth/org surfaces |

Deliberately public values: `NEXT_PUBLIC_*` env vars are published to the
browser by contract (`/api/public-config.js`), including
`NEXT_PUBLIC_GOOGLE_MAPS_API_KEY` and `NEXT_PUBLIC_BING_MAPS_KEY` — these are
browser-side keys and are *not* secrets; the server-side `GOOGLE_MAPS_API_KEY`
is. `x-user-google-key` is a user-supplied service key proxied to Google only.

## Trust boundaries

```
                         ┌──────────────────────────────────────────────┐
  (T1) browser clients ──┤  Axum edge: auth_gate → route middleware      │
                         │  session cookie / API key / HMAC / public    │
                         └──────┬───────────┬───────────┬──────────────┘
                                │           │           │
            (T2) PostgreSQL ◄───┤           │           ├───► (T3) Redis
                                │           │
        (T4) public feeds ◄─────┤           │           ├───► (T5) marketplace
          USGS/ISS/Overpass/    │           │              (PKCE, API-key
          Nominatim/weather/    │           │               exchange, tickets)
          source packages       │           │
                                │           ├───► (T6) camera/stream targets
            (T7) cross-service callers ─────┘              (SSRF boundary)
              (hub → globe HMAC)│
                                ├───► (T8) GlitchTip envelope tunnel
                                ├───► (T9) feedback webhook
                                └───► (T10) plugin JS in the browser
                                           (host-globals bridge)
```

### T1 — Browser client ↔ Axum edge

Everything a browser sends is attacker-controlled: headers, cookies, bodies,
paths, query strings, WebSocket frames.

Controls in place:

- `auth_gate` middleware (`routes.rs`) rejects `/api` requests without a
  better-auth session cookie unless the path is in `PUBLIC_API_PREFIXES`,
  and redirects unauthenticated page loads to `/login`; OPTIONS preflights
  pass through for CORS parity.
- Session endpoints implement the Better-Auth contract: form-CSRF checks on
  credential endpoints, router-level trusted-origin validation, secure-cookie
  derivation from the configured app URL.
- Fixed-window rate limiting on sensitive surfaces (marketplace, camera
  proxy, feedback, API keys, MCP, globe commands, relay, OSM search) with
  upstream `Retry-After`/429 semantics (`rate_limit.rs`).
- WebSocket `/api/stream` requires no first-message auth today (public route);
  plugin-websocket ticket negotiation uses first-message auth with a
  three-second timeout (`ws.rs`, `auth_routes.rs` `/api/auth/ticket`).

Open gaps: no request body-size ceiling beyond axum defaults and the
per-route feedback `Content-Length` check; no per-route timeouts on the
router; WS stream is unauthenticated at the socket layer (tracked in
`parity-plan.md`).

### T2 — Server ↔ PostgreSQL

`DATABASE_URL` carries DB credentials; credentials at rest are AES-256-GCM
encrypted (`ENCRYPTION_MASTER_KEY` → PBKDF2 → key). Session tokens are stored
server-side; API keys are stored HMAC-hashed (`ApiKeySigner`), never
plaintext. JWKS private keys live in Postgres — treat the DB as
secret-equivalent.

Risk: sqlx error text can carry Postgres DETAIL lines (constraint names and
bound values, e.g. an email on unique violation) — see
`secret-redaction-audit.md` finding R3.

### T3 — Server ↔ Redis

Optional (`REDIS_URL`) globe-state/MCP queue backend. Failure falls back to
in-memory state. Redis URLs may embed passwords; connection errors are logged
without echoing the URL (verified — `redis::RedisError` parse messages do not
include the URL).

### T4 — Server ↔ public feeds and source packages

Declarative data-source packages declare upstream URLs plus optional `auth`
(`envVar` + `query`|`header`) and `${VAR}` interpolation in URLs/headers
(`wwv-ingest/src/external.rs`). The server must not send source credentials
to any host other than the declared source URL — credential isolation is an
ingest invariant.

Risk: `interpolate_env` + query-auth place secrets **inside the request
URL**, so any error path that echoes the URL leaks the secret — confirmed
live (`nasa-firms-fires`), see audit finding R1. Header-auth sources (e.g.
`openaq-locations` via `X-API-Key`) do not put secrets in the URL.

### T5 — Server ↔ marketplace

PKCE connect/callback with signed state cookies; marketplace credentials are
stored AES-256-GCM encrypted; ticket exchange posts `apiKey` to
`{MARKETPLACE_URL}/api/auth/exchange` only. Marketplace CORS reflects origins
with a private-network exception per upstream. Grant tokens are HS256 with
short lifetimes; redirect targets are allowlist-validated.

### T6 — Server ↔ camera/stream targets (SSRF)

User-supplied `url` params are fetched server-side. `safe_fetch` enforces:
host allowlist (`PROXY_HOST_ALLOWLIST`, opt-in `*`), http/https only, literal
private-IP rejection (v4 private/loopback/link-local/unspecified/0.x and v6
loopback/unspecified/ULA/link-local), DNS resolution followed by pinning the
first public address, no redirects, and response-size caps.

Known weaknesses (report-only, see audit): `camera_test` uses an unpinned
reqwest client and a narrower private-host check (missing v6 ULA/link-local
and DNS-resolution checks); proxied request/iframe targets rely on the
allowlist, so `PROXY_HOST_ALLOWLIST=*` disables the boundary by design for
local development.

### T7 — Cross-service callers (hub → globe)

`x-service-signature` HMAC-SHA256 over `method\npathname\ntimestamp\nbody_hash`,
five-minute freshness window, constant-time compare, nonce replay protection
(Postgres with in-process fallback) — `cross_service.rs`. Protects
`/api/service/*`, `/api/provision/*`, `/api/internal/workspace/*`, and tier
synchronization. Missing `CROSS_SERVICE_SECRET` → all such requests rejected.

### T8 — Server ↔ GlitchTip

`/api/glitchtip-tunnel` forwards raw sentry envelopes to the configured DSN
with `GLITCHTIP_SECRET_KEY` in the upstream query. Envelope contents are
attacker-influenced diagnostics — the upstream key is never echoed back.

### T9 — Server ↔ feedback webhook

User-submitted feedback is POSTed to `FEEDBACK_WEBHOOK_URL` (validated
category + 100 KB cap + rate limit). The webhook URL is a bearer-style
secret; it is never echoed into responses.

### T10 — Server ↔ plugin code in the browser

Dynamic plugin bundles execute in the browser with upstream
`__WWV_HOST__` globals (vendored React/Cesium/SDK), JSON-verified props, a
bridge plugin-manager surface, and `PluginErrorBoundary` isolation so a
crashing plugin cannot take down the shell. Trust tiering (`builtIn`,
marketplace-verified, sideloaded) is manifest-declared; runtime capability
enforcement and a sandboxed executable host are still open parity work —
untrusted plugin bundles currently share the page's origin and session.

## Threat actors

- **Unauthenticated internet caller** — probes public routes, public health
  endpoints, static assets; can reach everything `auth_gate` allows.
- **Authenticated low-privilege user** — can call user-scoped APIs, MCP
  tools, camera proxy/test, feedback, marketplace install flows within their
  session; may try SSRF via `url` params, cross-tenant access, or rate-limit
  abuse.
- **Malicious/buggy plugin package** — declarative manifest or JS bundle;
  can declare upstream URLs, request capabilities, or crash at render time.
- **Compromised upstream feed** — serves malformed or hostile payloads to
  ingest parsers and proxy routes.
- **Log/stream observer** — anyone who can read server logs, the `/api/stream`
  broadcast, or `/api/health` output; assumes secrets must not appear there.
- **Cross-service impersonator** — attempts forged `x-service-signature`
  calls without `CROSS_SERVICE_SECRET`.
- **DNS/network attacker** — rebinding against server-side fetches, hostile
  redirects, or MITM on plaintext upstreams (rustls TLS on by default).

## Security invariants

1. Secrets never appear in HTTP responses, WebSocket frames, log lines, or
  error messages. (Currently violated — audit findings R1–R3.)
2. `NEXT_PUBLIC_*` values are the only env vars published to the browser.
3. Cross-service routes are unreachable without a valid signature + nonce.
4. Server-side fetches honor SSRF controls; source credentials are only sent
   to their declared endpoint.
5. Session/API-key material is stored hashed or encrypted; plaintext exists
   only in memory and in the one-time reveal response.
6. Every security-sensitive error is mapped to a contract-stable response —
   internal details must not widen the response contract silently.
7. Demo-edition convenience bypasses only exist behind `Edition::Demo`.

## Open gaps (parity-plan tracking)

| Gap | Status | Notes |
|---|---|---|
| Secret redaction in logs/error paths | **failing** | audit: `secret-redaction-audit.md` R1–R3 |
| Request size limits, per-route timeouts | open | axum defaults + feedback cap only |
| WebSocket auth + tenant isolation on `/api/stream` | open | public today; plugin ticket auth exists |
| Integration tests for every public route | open | smoke harnesses exist (`tools/*_smoke.py`) |
| CSRF/CORS policy review vs. deployment mode | partial | form-CSRF + origin checks on auth; camera stream CORS `*` per upstream |
| Load test (100k entities, concurrent WS) | open | `tools/load_smoke.py` exists; no documented run |
| Dependency scanning / SBOM | open | — |
| Docker production image + self-host docs | partial | `Dockerfile` + `docker-compose.yml` exist; no docs |
