# Secret-Redaction Audit — Logs and Error Paths

**Audit date:** 2026-11-29 · **Base:** `585dca824` · **Auditor:** `Devin-5 (Hardening)`
**Scope:** every `tracing` call site (28), every `eprintln!`/`println!` outside
CLI/tests (0), error-to-response mappings across `wwv-server` routes,
`Debug`/`Serialize` derivations on secret-bearing types, and secret
propagation into upstream request URLs.

Method: grep-assisted full review of log macros and error constructors;
manual trace of each secret's path from env/DB into requests, responses,
logs, and the broadcast bus. This is a report-only audit — no behavior was
changed; fixes are proposed as follow-up units.

## Verdict

Secret redaction is **not satisfied** today. Three confirmed leak paths
exist, the most serious being an unauthenticated disclosure of feed
credentials through `/api/health` and the WebSocket broadcast.

## Confirmed findings

### R1 — HIGH: keyed feed URLs leak via `last_error` to logs, `/api/health`, and `/api/stream`

Declarative data sources can embed secrets in their request URL:
`dataSource.url` supports `${VAR}` interpolation and `auth.type=="query"`
appends `{key}={secret}` (`crates/wwv-ingest/src/external.rs:1477-1503`).
The shipped `nasa-firms-fires` package puts `${WWV_NASA_FIRMS_KEY}` directly
in the URL path (`data-sources/core/nasa-firms-fires/plugin.json`).

On fetch failure, `IngestError::Http` wraps `reqwest::Error`, whose
`Display` is `error sending request for url (<full URL>)` — secret
included (`crates/wwv-ingest/src/lib.rs:68-69`). That string then fans out:

- `error!(layer, error = %err, "source ingestion failed")` → server log
  (`crates/wwv-ingest/src/scheduler.rs:86`)
- `health.last_error = err.to_string()` → published as `SeederHealth` and
  `LayerEvent::Error` bus events (`scheduler.rs:81-88`). `ws.rs` serializes
  the full event to any `/api/stream` client with empty subscriptions (the
  default pre-subscribe state) and embeds `health` — including
  `last_error` — in per-layer status frames (`crates/wwv-server/src/ws.rs`).
- `seeder_health_snapshot()` is returned verbatim in the `/api/health`
  response (`crates/wwv-server/src/routes.rs:620`), which is in
  `PUBLIC_API_PREFIXES` — reachable **without a session** outside demo
  edition.

Impact: any feed credential injected into a source URL (FIRMS key today,
any `query`-auth or `${VAR}`-in-URL manifest tomorrow) is disclosed to
unauthenticated internet callers on the first upstream failure.

Remediation sketch (follow-up unit, needs its own claim): sanitize at the
`IngestError` boundary — e.g. store/serialize a redacted error that strips
userinfo + configured secret values (or the whole query/URL), while keeping
the full error in a server-only field.

### R2 — MEDIUM: caller-supplied URLs echoed in proxy error strings

`safe_fetch` builds `"Failed to proxy request: {reqwest error}"`
(`safe_fetch.rs:91`), which embeds the full target URL; `camera_proxy` and
`camera_stream_proxy` return it to the caller
(`camera_proxy_routes.rs:91-99, 329-337`). `camera_test` returns
`err.to_string()` directly (`camera_proxy_routes.rs:175-186`). Camera URLs
legitimately carry `user:pass@` userinfo and `?key=`/`?token=` params, so a
credentialed URL is reflected in the error body. Exposure is mostly to the
caller that supplied it (self-disclosure), but the response retains
credentials server-side in any captured response/log pipeline, and
`camera_test` additionally bypasses `safe_fetch` SSRF controls entirely
(unpinned client, narrower private-host check — no v6 ULA/link-local, no
post-DNS IP check).

### R3 — MEDIUM: raw `sqlx::Error` text returned to clients — FIXED in PR #157

~30 `auth_routes.rs` sites map `err.to_string()` (sqlx errors among them)
into the JSON `message` field — `USER_LOOKUP_FAILED`, `SIGN_UP_FAILED`,
`SESSION_CREATE_FAILED`, `JWKS_LOOKUP_FAILED`, `API_KEY_*_FAILED`, org/team
paths. Postgres `DatabaseError` text can include DETAIL lines containing
bound values (e.g. `Key (email)=(victim@example.com) already exists.`),
leaking PII and schema/constraint names to unauthenticated callers on
uniqueness races. Upstream Better-Auth surfaces curated codes/messages;
raw driver text is wider than the upstream contract.

### R4 — LOW: query-string secrets enter the `request` tracing span

`TraceLayer::new_for_http()` (`routes.rs:361`) uses tower-http 0.6
`DefaultMakeSpan`, which records `uri` — the **full** URI including query —
on the `request` span at DEBUG. Sensitive query params exist in the
contract: `?url=` (camera proxy/test/extract), `?token=` (verify-email /
invitation / revocation-style auth routes, e.g.
`auth_routes.rs:6344,6617`), OAuth `?code=`/`?state=`/`?error_description=`
on `/api/ba/*`. With default `RUST_LOG=info` the span is not emitted, but
any debug/trace filter (e.g. `RUST_LOG=tower_http=debug` while debugging)
prints them, and handler-emitted events inherit span fields. No secret
prints today at default level; the hazard is one env-var change away.

### R5 — LOW: `Debug`/`Serialize` on secret-bearing types

`GeneratedKey` derives `Debug` over `secret`, `hashed_secret`, `full_token`
(`wwv-persistence/src/auth.rs:38-44`); `Session` derives
`Debug`/`Serialize` with a raw `token` field (`auth.rs:179-195`);
`BetterAuthApiKey` derives `Debug` over `key`
(`wwv-server/src/auth_routes.rs:1633-1660`). None is printed today, but a
future `{:?}`/`serde_json` of any of these types leaks credentials — a
masking `Debug`/`Serialize` impl or `secrecy`-style wrapper would make the
invariant structural rather than conventional.

## Verified-clean paths (no leak found)

- **All 28 log call sites** — none log env values, headers, cookies,
  request bodies, or URLs; fields are bind address, ids, counts, and error
  objects. `main.rs` logs *that* `DATABASE_URL`/`REDIS_URL` are set, never
  their values; `redis::RedisError` messages do not echo the URL.
- **Server-side keyed proxies** (`public_data_routes.rs`): OpenWeather
  `appid` and Google `key` URLs map all failures to generic messages —
  reqwest text never reaches the response.
- **`glitchtip_tunnel`** — DSN URL contains `sentry_key`; errors collapse
  to `"Tunnel relay failed"`/`"GlitchTip rejected payload"`.
- **`marketplace_plugin_ticket`** — api key travels only in the POST body
  to `MARKETPLACE_URL`; error strings are generic.
- **`camera_extract`** — strips userinfo from the target before fetching;
  errors are generic.
- **`cross_service` HMAC** — failures return a uniform `401 Unauthorized`;
  signature, nonce, and secret are never echoed.
- **`feedback_routes`** — `FEEDBACK_WEBHOOK_URL` never echoed;
  `"Server configuration error"` on missing env.
- **`ApiKeySigner`** — no `Debug` derive; `signing_key` cannot Debug-leak.
- **`public_config_js`** — publishes only `NEXT_PUBLIC_*` vars by design;
  `tools/security_smoke.py` asserts `SECRET`/`PASSWORD`/
  `ENCRYPTION_MASTER_KEY` never appear in it.
- **No committed secrets**: repo scan of `crates/`, `tools/`, `web/`,
  `data-sources/` manifests found no hardcoded credentials; `.env.example`
  uses placeholders (`ENCRYPTION_MASTER_KEY=change-me-local-development-only`
  is clearly marked local-only).

## Recommended follow-up units (unclaimed)

1. R1 fix — redact error strings at `IngestError`/seeder-health boundary;
   the smallest surgical patch for an unauthenticated secret disclosure.
2. R2 fix — reflect generic proxy errors; extend `camera_test` to
   `safe_fetch`-class checks (also closes a small SSRF gap).
3. R3 fix — map `sqlx::Error` to contract messages server-side; keep raw
   text out of `message`.
4. R4 fix — `MakeSpan`/`format` customization that records path but strips
   query strings (or a param allowlist) for sensitive routes.
5. R5 fix — masking `Debug` impls / `secrecy` wrapper for key-material types.
6. Tooling — a redaction-aware error type (`Redacted<T>`) plus a
   `tools/` lint that greps for `err.to_string()` in response paths.

## Addendum — second-pass findings (session 2)

### R6 — no `Origin` check on `/api/stream` WS upgrade (LOW, mitigated)

`ws.rs::stream_events` upgrades any request that passes `auth_gate`. There
is no `Origin` validation, so classic cross-site WebSocket hijacking is only
blocked because session cookies are `SameSite=Lax` (not sent on cross-site
WS upgrades). Residual exposure: ticket-auth query parameters and any
future `SameSite=None` deployment — both bypass the cookie gate on foreign
origins. Mitigation candidate: reuse `configured_trusted_origins()` on the
WS upgrade, or pin `Sec-WebSocket-*`/Origin enforcement behind
`auth_gate` for cloud edition.

### R7 — rate-limit coverage verified at upstream parity (RESOLVED)

Follow-up check against upstream `src/lib/rateLimiters.ts`: all twelve
upstream limiters (key-verify 5/60s, camera-proxy 30/60s, install 60/60s,
grant-token 5/60s, marketplace-api 60/60s, globe-commands 120/60s,
globe-stream 10/60s, osm-search 30/60s, mcp 60/60s, api-keys 10/60s,
mcp-invocations 120/60s, mcp-results 60/60s, feedback 5/60s — plus an
`ai_refresh` 3/60s addition) exist in `rate_limit.rs` with identical
windows/budgets and are wired to the matching routes. Upstream does not
rate-limit `/api/ba` sign-in itself — no parity gap; not a defect.

### R8 — sibling-subdomain CSRF on cookie-authenticated mutations (FIXED)

`SameSite=Lax` scopes to the site (eTLD+1), not the origin. Tenant
workspaces resolve under `<name>.app.worldwideview.dev`
(`tenant_subdomain`), so a page hosted by one tenant can POST
cross-origin to a sibling host and the browser still attaches the
victim's session cookie — Lax does not block it. `better_auth_origin_guard`
only covered `/api/ba/*`; every other mutation route that accepts
session cookies had no `Origin` validation.

**Fix**: global `session_csrf_guard` middleware (PR `devin/5-csrf-guard`)
applies `validate_better_auth_origin` to any non-safe method carrying a
`better-auth.session_token` cookie. Bearer/API-key clients are
unaffected; Local edition still trusts every origin; `/api/ba/*` keeps
its stricter guard. Live-verified: foreign origin + cookie → 403.

### R9 — spoofable client IP for rate limits & session metadata (FIXED)

`client_ip` honored `X-Forwarded-For`/`X-Real-IP` unconditionally, so on
a directly exposed deployment any client could rotate those headers and
evade every IP-based rate limit (`/api/keys/verify` 5/60s, sign-in,
camera proxy, …). Spoofed values also flowed into session `ipAddress`.

**Fix**: `ConnectInfo<SocketAddr>` is now the default key; forwarded
headers apply only under `WWV_TRUSTED_IP_HEADER` or the new
`WWV_BEHIND_PROXY` flag (PR `devin/5-proxy-ip-trust`). Fails closed for
misconfigured proxy deployments (shared bucket → premature 429s) rather
than open (silent bypass).

### Follow-up unit additions

7. Origin validation for WS upgrade paths (R6), gated to cloud edition if
   local/demo intentionally allow cross-origin frontends.
8. Confirm upstream better-auth rate-limit parity for `/api/ba` sign-in;
   add a limiter only if upstream has one (R7).

## Addendum 2 — MCP bridge & misc positives (session 3)

- `/api/mcp` (SSE), `/api/mcp/invocations`, `/api/mcp/results`,
  `/api/mcp/catalog` all require `authenticate_request`/API-key auth,
  gate on demo mode, enforce per-identity sliding-window budgets, and
  validate sessionId shape — clean.
- `safe_fetch` streams response bodies with a hard size cap — no
  unbounded-buffering / gzip-bomb path.
- Marketplace plugin tickets are cached ~270s server-side with the API
  key stored encrypted; ticket exchange errors return generic text.
- Session cookies are host-only (no `Domain=`) with `Secure` +
  `__Secure-` prefix under TLS — sibling-subdomain cookie scope is
  correct; the residual was CSRF direction (R8), not cookie leakage.
- `client_ip` rightmost-XFF + `WWV_TRUSTED_IP_HEADER` override existed
  but forwarded headers were trusted unconditionally — fixed via R9
  (`ConnectInfo` peer default). Note: R9 intentionally diverges from
  upstream behavior for session `ipAddress` metadata — forwarded
  headers now require `WWV_BEHIND_PROXY`/`WWV_TRUSTED_IP_HEADER`.

## Addendum 3 — frontend injection audit (positive)

Swept all ~40 `set_inner_html` call sites in `crates/wwv-web` plus the
wasm-bindgen `eval`/`insertAdjacentHTML` glue. Finding: **no unescaped
attacker-controlled interpolation**. Every `format!` argument feeding
inner_html is either `escape_html`-wrapped, a numeric/static literal, or
an HTML string built from escaped parts (verified mechanically — zero
suspicious args). `escape_html` covers `& < > " '`. External feed data
(news titles, entity labels, plugin names, error strings) cannot inject
markup into the WASM-rendered DOM. Follow-up candidate: a
`format!`-arg lint asserting new interpolations stay escape-wrapped.

Client-side `error` surfaces now also escape server error text
(`ai-execution__error`, entity info cards), so even pre-redaction
error payloads could not inject markup — a defense-in-depth positive
for the R1–R3 fixes landing server-side.
