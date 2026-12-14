# Environment Variable Reference

Complete catalog of server env vars, grouped by surface. Secret vars are
marked **[secret]** — never log or echo them (see
`docs/secret-redaction-audit.md`). Defaults shown where code sets them.

## Runtime / edition

| Var | Default | Purpose |
| --- | --- | --- |
| `WWV_BIND` | `127.0.0.1:8080` | Server bind address |
| `WWV_EDITION` | `local` | `local` / `demo` / `cloud` deployment edition |
| `NEXT_PUBLIC_WWV_EDITION` | — | Edition override checked alongside `WWV_EDITION` |
| `NODE_ENV` | `production` | Node-style env flag; `!= "production"` enables dev paths |
| `WWV_ADMIN_EMAIL` | — | Seed/demo admin account email |
| `WWV_DEMO_ADMIN_SECRET` | — | **[secret]** Demo admin bootstrap secret |

## Persistence / cross-service secrets

| Var | Default | Purpose |
| --- | --- | --- |
| `DATABASE_URL` | — | **[secret]** Postgres DSN; unset ⇒ auth/persistence 503 |
| `REDIS_URL` | — | **[secret]** Redis for globe state/command queues |
| `BETTER_AUTH_SECRET` | `dev-secret` | **[secret]** Session signing (dev fallback is local-only) |
| `API_KEY_HMAC_SECRET` | — | **[secret]** HMAC secret for engine API-key probes |
| `CROSS_SERVICE_SECRET` | — | **[secret]** Service-to-service HMAC signature secret |
| `ENCRYPTION_MASTER_KEY` | — | **[secret]** Master key for at-rest credential encryption |
| `GLITCHTIP_*` | — | **[secret]** Error-reporting (server URL, project id, key) |

## Auth surface

| Var | Default | Purpose |
| --- | --- | --- |
| `BETTER_AUTH_URL` | — | Public base URL for better-auth callbacks |
| `BETTER_AUTH_TRUSTED_ORIGINS` | — | Comma-separated origin allowlist (wildcards ok) |
| `NEXT_PUBLIC_APP_URL` | — | App URL published in `public-config.js` |
| `WWV_TRUSTED_IP_HEADER` | — | Header trusted for client IP (rate limiting) |
| `NEXT_PUBLIC_WWV_TENANT_DOMAIN` | — | Multi-tenant domain hint |
| `WWV_TICKET_AUTH_PLUGINS` | — | Plugins allowed to mint ticket-auth sessions |

## External APIs (published to `public-config.js` only when `NEXT_PUBLIC_`)

| Var | Purpose |
| --- | --- |
| `NEXT_PUBLIC_BING_MAPS_KEY` / `NEXT_PUBLIC_BING_MAPS_CULTURE` (`en-US`) | Bing tiles **[secret]** |
| `NEXT_PUBLIC_GOOGLE_MAPS_API_KEY` / `GOOGLE_MAPS_API_KEY` | Google tiles **[secret]** |
| `OPENWEATHERMAP_API_KEY` | Weather proxy key **[secret]** |
| `WSDOT_API_KEY` | WSDOT traffic key **[secret]** |
| `MARKETPLACE_URL` / `NEXT_PUBLIC_WWV_MARKETPLACE_URL` | Marketplace base URL |
| `MARKETPLACE_API_KEY` | Marketplace ticket auth **[secret]** |
| `NEXT_PUBLIC_HUB_REDIRECT_URL` | Cloud hub redirect |
| `FEEDBACK_WEBHOOK_URL` | Feedback relay webhook **[secret]** |
| `GLITCHTIP_SERVER_URL` / `GLITCHTIP_PROJECT_ID` / `GLITCHTIP_SECRET_KEY` | Client error-reporting relay (Sentry-tunnel pattern) **[secret]** |
| `WWV_ISS_URL` / `WWV_USGS_URL` | Override default feed endpoints |

## Ingest / sources

| Var | Default | Purpose |
| --- | --- | --- |
| `WWV_ENABLE_LIVE_INGEST` | off | Master switch for public feed polling |
| `WWV_LOADTEST_ENTITIES` | — | Synthetic entity source for load tests |
| `WWV_DATA_SOURCE_DIRS` | `data-sources` | Source package search roots (colon/semicolon list) |
| `WWV_DATA_SOURCE_PROFILE` | `core` | Source profile selection |
| `WWV_ENABLED_SOURCES` / `WWV_DISABLED_SOURCES` | — | Source allow/deny lists |
| `WWV_INGEST_CONCURRENCY` | — | Scheduler parallelism cap |
| `WWV_STREAM_INITIAL_ENTITY_CAP` / `WWV_STREAM_LAYER_ENTITY_CAP` | unbounded | Websocket bootstrap/per-layer entity caps |
| `WWV_DEFAULT_LAYER_ENTITY_BUDGET` | `5000` | Browser per-layer rendering budget |
| `WWV_COMPACT_MANIFEST_CATALOG` | off | Serve active/native manifests only to the browser |
| `WWV_AUTO_ENABLE_ACTIVE_SOURCES` / `WWV_AUTO_ENABLE_ACTIVE_SOURCE_LIMIT` | auto ≤200 | Browser startup auto-enable controls |
| `WWV_ALLOW_UNAUTHENTICATED_LOCAL` | off | Literal-loopback-IP-only no-database local access escape hatch |
| `WWV_SOURCE_HTTP_TIMEOUT_MS` | — | Per-request feed timeout |
| `WWV_INGEST_HOST_MIN_INTERVAL_MS` | `500` | Minimum same-host request spacing; adaptive backoff raises it on 429s |
| `WWV_INGEST_QUARANTINE_MODE` | `row` | `row` writes malformed source rows/payload prefixes to quarantine JSONL; `off` disables |
| `WWV_INGEST_QUARANTINE_DIR` | `runtime/ingest-quarantine` | Quarantine output root, organized as `<plugin>/<yyyymmdd>.jsonl` |
| `WWV_AI_NEWS_FEEDS` / `WWV_AI_REFRESH_SECONDS` / `WWV_DISABLE_AI_INTELLIGENCE` | — | AI news layer controls |
| `WWV_TRADING_MODE` / `WWV_TRADING_AUTONOMY` | — | Execution layer gating |
| Feed-manifest `${VAR}` interpolations | — | Per-source keys (e.g. `WWV_NASA_FIRMS_KEY`) **[secret]** |

## Proxy / outbound

| Var | Default | Purpose |
| --- | --- | --- |
| `PROXY_HOST_ALLOWLIST` | — | Extra hosts allowed for outbound proxy fetches |
| `WWV_BEHIND_PROXY` | off | Honor `X-Forwarded-For`/`X-Real-IP` for client IP (rate limits, session metadata) |
| `WWV_PROXY_ALLOW_LOCAL` | off | Allow private/loopback targets (dev cameras) |
| `WWV_ENGINE_URL` | — | Engine WebSocket URL override for `wwv-ci-probe` |
| `WWV_DATA_ENGINE_URL` / `NEXT_PUBLIC_WWV_PLUGIN_DATA_ENGINE_URL` | — | Local plugin data engine endpoint |
| `NEXT_PUBLIC_WWV_LOCAL_ENGINE_PORT` (`5000`) / `NEXT_PUBLIC_WWV_LOCAL_ENGINE_BLOCKLIST` | — | Local engine discovery |
| `WWV_ENGINE_DISCOVERY_TIMEOUT_MS` | `2000` | Engine probe timeout |
| `WWV_REGISTRY_URL` | — | Plugin registry endpoint |

## Plugins / web

| Var | Purpose |
| --- | --- |
| `DEFAULT_PLUGINS` / `NEXT_PUBLIC_DEMO_DEFAULT_PLUGINS` / `WWV_SKIP_DEFAULT_PLUGINS` | Plugin bundle selection |
| `WWV_PLUGIN_DEV` | Dev-mode plugin loading |
| `WWV_ENABLE_SIDELOAD` | Sideloaded plugin manifests |
| `NEXT_PUBLIC_WWV_AGENT_BUS_ENABLED` | Agent bus feature flag |
| `NEXT_PUBLIC_WWV_BUILD_ID` (`dev`) / `NEXT_PUBLIC_WWV_BUILD_AT` | Build stamping |

## Rate limiting

| Var | Purpose |
| --- | --- |
| `MCP_INVOCATIONS_WINDOW_MS` | MCP invocation limiter window |

## Request guards / hardening

| Var | Default | Purpose |
| --- | --- | --- |
| `WWV_MAX_BODY_BYTES` | `2097152` | Request body cap for buffered extractors |
| `WWV_REQUEST_TIMEOUT_MS` | `600000` | Per-route handler timeout (streaming endpoints exempt) |
| `WWV_CSP` | report-only policy | Content-Security-Policy override (`off`/`""` disables) |
| `WWV_CSP_ENFORCE` | off | Emit `Content-Security-Policy` instead of `…-Report-Only` |
| `WWV_WS_READY_ENTITY_CAP` | `0` (unbounded) | Max entities in the initial WebSocket `ready` snapshot |

See `docs/threat-model.md` for which vars cross trust boundaries.
