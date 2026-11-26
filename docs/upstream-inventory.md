# Upstream Inventory

Generated from `silvertakana/worldwideview` commit `33df7a5b7f89c9d9d432400937fa45aa7481d683` (2026-09-26T17:23:38+12:00). This is a translation aid, not a claim of completed parity.

## Surface summary

- API routes: **67** `route.ts` files under `src/app/api`.
- Plugin SDK packages: `wwv-plugin-sdk`, `wwv-cli`, `wwv-ci-probe`, `wwv-lib-aviation`, `wwv-lib-incidents`.
- State store files include globe, layers, timeline, ui, filter, data, config, favorites, geojson through the combined store, plus alerts and seeder-health slices. The upstream `AGENTS.md` “nine slices” statement is stale relative to the checked-in tree.
- Built-in plugin source in this repository: `src/plugins/geojson` (`id: geojson`, bundle format). Most data-layer implementations are external marketplace/data-engine packages rather than hard-coded globe built-ins.
- Server-rendered API behavior is organized around better-auth sessions, API-key fallback auth, PostgreSQL/Prisma persistence, marketplace/cloud tenancy, MCP browser relay, and an external data engine.

## Critical translation invariants

1. `GeoEntity` is flat: `id`, `pluginId`, `latitude`, `longitude`, optional `altitude`, `heading`, `speed`, `timestamp`, optional `label`, and `properties`.
2. Plugin manifests are security-critical: entry URLs are relative or restricted to localhost, `*.worldwideview.dev`, `cdn.jsdelivr.net`, `unpkg.com`, or configured marketplace hosts; protocol-relative and slash-backslash forms are rejected.
3. Declarative plugin `pollInterval` is milliseconds and defaults to `30_000`.
4. Upstream entity search/region responses are wrappers containing compact search results (`id`, `pluginId`, `name`, `latitude`, `longitude`), not raw `GeoEntity` arrays.
5. Entity query auth is session-first with Bearer API-key fallback; entity data itself is global rather than per-user scoped.
6. The MCP architecture is frontend-relay: the server composes and dispatches tool invocations, while plugin tool execution happens in browser-hosted plugins.
7. Rendering uses primitive collections; billboard and point rendering options must not be mixed.
8. Plugin stream URLs are plugin-specific; no single assumed shared pipe.
9. The application editions are `local`, `cloud`, and `demo`; demo mode forbids selected API surfaces.
10. The exact API surface below is the completion inventory. Response examples and validation behavior must be translated from each upstream `route.ts`, not inferred from this table alone.

## API route inventory

### Agent / MCP / globe / system

| Route | Methods | Auth | Demo behavior | Explicit statuses | Runtime |
|---|---|---|---|---|---|
| `agent/publish` | `POST` | session | - | 400,401 | nodejs |
| `agent/stream` | `GET` | session | - | 401 | nodejs |
| `build` | `GET` | none | - | - | - |
| `dev/load-unpacked` | `OPTIONS,POST` | none | - | 200,204,400,403,500 | - |
| `feedback` | `POST` | none | - | 400,413,500,502 | nodejs |
| `glitchtip-tunnel` | `POST` | none | - | 500 | - |
| `globe/commands` | `GET` | session+apikey | demo-403 | 400,401,403 | nodejs |
| `globe/commands/stream` | `GET` | session+apikey | demo-403 | 400,401,403 | nodejs |
| `globe/state` | `POST` | session+apikey | - | 400,401,403 | nodejs |
| `health/readiness` | `GET` | none | - | - | - |
| `health` | `GET` | none | - | - | - |
| `instance/[id]` | `DELETE` | none | - | 404 | - |
| `instance/[id]/status` | `GET` | none | - | 404 | - |
| `instance/[id]/tier` | `POST` | none | - | 400,404 | - |
| `instance` | `GET,POST` | none | - | 400,409 | - |
| `internal/workspace/[subdomain]` | `GET` | none | - | 404,500 | - |
| `mcp/catalog` | `POST` | session+apikey | - | 400,401,403,413 | nodejs |
| `mcp/invocations` | `GET` | session+apikey | - | 400,401,403,429 | nodejs |
| `mcp/results` | `POST` | session+apikey | - | 400,401,403,413 | nodejs |
| `mcp` | `DELETE,GET,POST` | apikey | - | 200 | - |
| `provision` | `POST` | none | - | 400,409,503 | - |
| `service/ping` | `GET` | none | - | - | - |
| `service/tier` | `GET` | none | - | 400,401,403,404 | - |
| `service/tier-lock-sweep` | `POST` | none | - | 500 | - |
| `service/tier-sync` | `POST` | none | - | 400,404,500,503 | - |

### Auth / user / alerts / entity query

| Route | Methods | Auth | Demo behavior | Explicit statuses | Runtime |
|---|---|---|---|---|---|
| `alerts/[id]` | `DELETE,PATCH` | session | - | 403,404,422,500 | nodejs |
| `alerts/events` | `POST` | session | - | 201,403,404,422,500 | nodejs |
| `alerts` | `GET,POST` | session | - | 201,403,422,500 | nodejs |
| `api-keys/[id]` | `DELETE` | session | - | 401,403,404,500 | nodejs |
| `api-keys` | `GET,POST` | session | - | 201,401,403,422,500 | nodejs |
| `auth/revoke` | `POST` | session | - | 401 | nodejs |
| `auth/setup-status` | `GET,OPTIONS` | none | - | 503 | - |
| `auth/ticket` | `GET` | session | - | 400,401,500,502 | nodejs |
| `ba/[...all]` | `-` | none | - | 500 | - |
| `keys/verify` | `POST` | session | - | 400,401,500 | nodejs |
| `user/favorites` | `DELETE,GET,POST` | session | - | 400,401,500 | nodejs |
| `v1/entities/region` | `GET` | session+apikey | demo-403 | 400,401,403,500 | nodejs |
| `v1/entities/search` | `GET` | session+apikey | demo-403 | 400,401,403,500 | nodejs |

### Marketplace / plugin management

| Route | Methods | Auth | Demo behavior | Explicit statuses | Runtime |
|---|---|---|---|---|---|
| `marketplace/callback` | `GET` | session | - | - | - |
| `marketplace/check-updates` | `GET` | none | - | 403,500 | - |
| `marketplace/connect` | `GET` | session | - | 403 | - |
| `marketplace/disable` | `OPTIONS,POST` | none | - | 400,403,500 | - |
| `marketplace/disabled-builtins` | `GET,OPTIONS` | none | - | - | - |
| `marketplace/enable` | `OPTIONS,POST` | none | - | 400,403,500 | - |
| `marketplace/grant-token` | `GET` | session | - | 400,403,500 | nodejs |
| `marketplace/install` | `OPTIONS,POST` | none | - | 400,403,500 | nodejs |
| `marketplace/install-redirect` | `GET` | session | - | 400,403,500 | nodejs |
| `marketplace/load` | `GET,OPTIONS` | session | - | - | nodejs |
| `marketplace/sideload` | `POST` | none | - | 400,403,500 | - |
| `marketplace/status` | `GET` | session | - | 500 | - |
| `marketplace/uninstall` | `OPTIONS,POST` | none | - | 400,403,404,500 | nodejs |
| `plugins/osm-search` | `POST` | session | - | 400,401,500,504 | - |

### Camera / places / weather / public data

| Route | Methods | Auth | Demo behavior | Explicit statuses | Runtime |
|---|---|---|---|---|---|
| `camera/extract` | `GET` | session | - | 400,401,404,500 | nodejs |
| `camera/list` | `GET` | none | - | - | - |
| `camera/proxy/iframe` | `GET` | session | - | 200,400,401,502 | nodejs |
| `camera/proxy` | `GET` | session | - | 400,401,502 | nodejs |
| `camera/proxy/stream` | `GET,OPTIONS` | session | - | 200,204,400,401,502 | nodejs |
| `camera/test` | `GET` | none | - | 400,403 | - |
| `camera/traffic` | `GET` | none | - | 502 | - |
| `earthquake` | `GET` | none | - | 502 | - |
| `iss/positions` | `GET` | none | - | 400,502 | - |
| `iss` | `GET` | none | - | 502 | - |
| `iss/tle` | `GET` | none | - | 502 | - |
| `places/details` | `GET` | none | - | 400,404,500 | - |
| `places/search` | `GET` | none | - | 400,500 | - |
| `weather/layers` | `GET` | none | - | - | - |
| `weather/tile/[z]/[x]/[y]` | `GET` | none | - | 200,400,502,503 | - |

## Immediate sequential translation order

1. Core plugin/runtime contracts (`wwv-plugin-sdk`, manifest parsing/validation, polling/cache/plugin manager semantics).
2. Persistence/auth foundations because they gate the largest route group.
3. Entity query/data-engine compatibility and streaming contracts.
4. Marketplace/cloud tenancy and plugin installation.
5. Camera/places/weather proxy surfaces.
6. MCP frontend relay and agent streaming.
7. Frontend state/rendering/timeline behavior.
