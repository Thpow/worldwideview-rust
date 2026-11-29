# Self-Hosting WorldWideView Rust

This document describes the current production-image and self-hosting path.
It reflects what exists today; limitations are marked rather than smoothed
over. For security posture and trust boundaries see
[`threat-model.md`](threat-model.md).

## Topology

A single `wwv-server` process serves the globe shell, REST/WebSocket API,
ingestion scheduler, and (optionally) auth/persistence:

- **Required:** nothing — the server runs with no env vars in `local`
  edition, in-memory only.
- **Optional:** PostgreSQL (`DATABASE_URL`) for users, sessions, API keys,
  favorites, alerts, installed plugins, and marketplace credentials;
  Redis (`REDIS_URL`) for multi-instance globe-state/MCP queues (in-memory
  fallback otherwise).
- **Outbound:** public feeds (USGS, ISS, Nominatim, Overpass, weather,
  source-package URLs) and optional marketplace/GlitchTip/webhook targets.

TLS termination is not built in — put the server behind a reverse proxy
(nginx, Caddy, traefik, cloud LB). Forward `Host`/`X-Forwarded-Proto`
(headers are consumed by URL-derivation code) and, for trusted client-IP
rate limiting, set `WWV_TRUSTED_IP_HEADER` to your proxy's IP header
(or `WWV_BEHIND_PROXY=1` to honor `X-Forwarded-For`/`X-Real-IP` —
pending PR #171: without either flag the socket peer is used, so all
clients would share the proxy's single rate-limit bucket).

## Docker image

`Dockerfile` is a two-stage build:

1. `rust:1-bookworm` builder → `cargo build --release -p wwv-server`
2. `debian:bookworm-slim` runtime — non-root `wwv` (uid 10001), the binary,
   and `web/` static assets; `WWV_BIND=0.0.0.0:8080`, exposes 8080.

```bash
docker build -t wwv-rust .
docker run --rm -p 8080:8080 wwv-rust
# open http://localhost:8080
```

Known limitations (reported, not hidden):

- The image does **not** ship `data-sources/` — set
  `WWV_DATA_SOURCE_DIRS` to a mounted directory if you want the external
  source catalog; built-in sources (USGS, ISS) work without it.
- No `HEALTHCHECK` is declared; `/api/health` and `/api/health/readiness`
  are the probe endpoints (readiness also reports `seederHealth`).
- The image contains no database; Postgres/Redis are external services.

## docker-compose

```bash
docker compose up --build
```

`docker-compose.yml` starts only the app container on `8080:8080` with
`WWV_ENABLE_LIVE_INGEST=true`. For a full deployment add services for
Postgres (16+) and Redis (7+) and pass the URLs:

```yaml
    environment:
      DATABASE_URL: postgres://wwv:${DB_PASSWORD}@postgres:5432/wwv
      REDIS_URL: redis://redis:6379
      BETTER_AUTH_SECRET: ${BETTER_AUTH_SECRET}
      API_KEY_HMAC_SECRET: ${API_KEY_HMAC_SECRET}
      ENCRYPTION_MASTER_KEY: ${ENCRYPTION_MASTER_KEY}
      NEXT_PUBLIC_APP_URL: https://globe.example.com
      PROXY_HOST_ALLOWLIST: "*"
```

Generate secrets independently (`openssl rand -hex 32`); in cloud/demo
editions `API_KEY_HMAC_SECRET` **must differ** from `BETTER_AUTH_SECRET`
(enforced at startup via `ApiKeySigner::from_env`). Never commit real
values — keep them in your orchestrator's secret store or an untracked
`.env` (the repo ships only `.env.example` placeholders).

## Environment reference

### Editions

`WWV_EDITION` (or `NEXT_PUBLIC_WWV_EDITION`): `local` (default), `demo`,
`cloud`. Cloud enables tenant-subdomain gating via
`NEXT_PUBLIC_WWV_TENANT_DOMAIN`; demo relaxes session requirements but
gates admin surfaces behind `WWV_DEMO_ADMIN_SECRET` /
`WWV_ADMIN_PASSWORD`.

### Secrets (never publish, never log)

`BETTER_AUTH_SECRET`, `API_KEY_HMAC_SECRET`, `ENCRYPTION_MASTER_KEY`,
`CROSS_SERVICE_SECRET`, `DATABASE_URL`, `REDIS_URL`, `GLITCHTIP_*`,
`FEEDBACK_WEBHOOK_URL`, `WWV_DEMO_ADMIN_SECRET`, `WWV_ADMIN_PASSWORD`,
`MARKETPLACE_API_KEY` (DB-stored, encrypted at rest),
`OPENWEATHERMAP_API_KEY`, `GOOGLE_MAPS_API_KEY`, `WSDOT_API_KEY`, and any
`envVar` referenced by data-source manifests (e.g. `WWV_NASA_FIRMS_KEY`,
`WWV_OPENAQ_API_KEY`).

### Public (`NEXT_PUBLIC_*` — shipped to the browser by contract)

`NEXT_PUBLIC_APP_URL`, `NEXT_PUBLIC_WWV_*`, `NEXT_PUBLIC_BING_MAPS_*`,
`NEXT_PUBLIC_GOOGLE_MAPS_API_KEY`, `NEXT_PUBLIC_MARKETPLACE_URL`, plus
any `NEXT_PUBLIC_WWV_PLUGIN_*` injected into plugin contexts.

### Operational

`WWV_BIND`, `RUST_LOG`, `WWV_ENABLE_LIVE_INGEST`, `WWV_DATA_SOURCE_DIRS`,
`WWV_DATA_SOURCE_PROFILE`, `WWV_ENABLED_SOURCES`/`WWV_DISABLED_SOURCES`,
`WWV_INGEST_CONCURRENCY`, `WWV_SOURCE_HTTP_TIMEOUT_MS`,
`PROXY_HOST_ALLOWLIST` (`*` = permissive; restrict for camera proxying),
`WWV_PROXY_ALLOW_LOCAL`, `WWV_TRUSTED_IP_HEADER`, `WWV_TICKET_AUTH_PLUGINS`,
`WWV_PLUGIN_DEV`/`WWV_ENABLE_SIDELOAD` (dev-only plugin loading).

## Operations

- **Health:** `GET /api/health`, `GET /api/health/readiness`
- **Logs:** structured `tracing` to stdout; `RUST_LOG` filters. Note: at
  `debug`/`trace` levels more internals appear — see
  `secret-redaction-audit.md` for what is and isn't covered.
- **Persistence backup:** back up the Postgres database (users, sessions,
  API keys, credentials, alerts, favorites, installed plugins, nonces).
  Redis contents are ephemeral (globe state, MCP queues).
- **Upgrades:** build from the target commit; the image has no bundled
  migrations runner — `wwv-server` runs `database.migrate()` on startup
  when `DATABASE_URL` is set.

## Checklist status

The `parity-plan.md` item "Docker production image and documented
self-hosting path" is satisfied by `Dockerfile` + `docker-compose.yml` +
this document, with the caveats above. Optional follow-ups (unclaimed):
bundled Postgres compose profile, `HEALTHCHECK`, `data-sources` in image
or documented volume mount, and SBOM/dependency scanning.
