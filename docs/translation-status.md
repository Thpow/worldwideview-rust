# Rust Translation Status

This file tracks the current direct-translation state. It is a parity aid, not a completion claim.

## Translated foundations

- Flat upstream `GeoEntity` wire contract and compact entity search-result wrappers.
- Plugin manifest wire types, unknown-value preservation, upstream validation, and WWV manifest safe hydration.
- Declarative plugin loaders, JSON/GeoJSON mapping, polling-interval semantics, layer/render defaults, and the built-in GeoJSON importer.
- Rust `WorldPlugin` lifecycle/context contract, registry, polling manager, memory cache tier, and runtime events.
- PostgreSQL DDL mirroring the upstream Prisma tables, Better-Auth-compatible credential/session foundations, HMAC API-key generation/authentication, favorites/settings/installed-plugin/alert persistence helpers.
- Better-Auth-compatible sign-up/sign-in/session endpoints, API-key management, user favorites, alert rules/events, marketplace install/load/status/enable/disable/uninstall foundations.
- Earthquake and ISS public proxies, Google Places proxy, OpenWeather layer/tile proxy, OSM search proxy, unpacked-plugin development route, build/service health routes.
- Camera adapter registry with caching plus Caltrans, GDOT, TfL, 511NY, WSDOT, NCDOT, and OSM surveillance adapters.
- Stateless JSON-RPC MCP foundation with initialize/ping/tools-list/resources and server-side entity query tools.
- Initial maximum-Rust browser shell: entity state, websocket reconciliation, layer counts/status UI, rendering decisions, and Cesium entity update orchestration now run in Rust/WASM; JavaScript is limited to Cesium viewer construction and primitive interop.

## Validation performed

- `cargo fmt --all --check`, `cargo check --workspace`, `cargo test --workspace`, and `cargo check -p wwv-web --target wasm32-unknown-unknown` pass locally; GitHub Rust CI has passed on recent pushes.
- Browser smoke validation showed the Rust/WASM shell rendering 206 earthquake entities plus one ISS entity through the Cesium bridge with live websocket state.
- PostgreSQL smoke validation performed against `postgres:17-alpine` in Docker: schema migration, sign-up/session lookup, API-key create/list/authentication, favorites persistence, entity-route 401s without auth, and MCP initialize/tools-list succeeded.

## Known parity gaps

- Dynamic ES-module bundle plugin execution is not yet embedded in Rust; the runtime currently exposes Rust-native lifecycle contracts.
- Browser IndexedDB persistence, complete Zustand slice behavior, timeline playback, filters, clustering, HUD/UI, upstream React/Cesium interaction details, and plugin-specific frontend modules are not yet translated. The initial WASM shell preserves only the existing scaffold UX. Core upstream Zustand slice semantics for globe, layers, timeline, UI selection/panels, filters, data, config, favorites, alerts, and seeder health now have a direct Rust `AppStore` translation used by the WASM shell for entity state. Layer visibility controls now follow the upstream shared activation semantics: disabling clears entities/counts and dependent selection state. Deterministic per-layer entity budgets are translated with stable FNV-1a thinning, total-versus-rendered counts, and budget metadata. The animation-loop playback clock now has a direct Rust translation covering scrub resynchronization, playback speed, end clamping, 15fps store throttling, and live-clock reanchoring. Engine-websocket protocol helpers now cover plugin-id normalization, exponential backoff with jitter constants, auth/cleanup timing constants, and defensive snapshot-freshness extraction. Timeline synchronization threshold/availability decisions are translated. The bottom timeline shell now supports playback mode, play/pause state, speed selection, scrubbing, live-clock ticking, and end-of-range clamping. The primitive pipeline now performs upstream-style mathematical horizon culling with dynamic/static processing cadence. Globe commands now use upstream `type` wire shapes, are server-validated, broadcast over the live stream, and execute camera/layer/timeline/entity-focus behavior in Rust/WASM. Browser sessions now maintain upstream tab-scoped UUIDs, report camera state back into Rust, and POST upstream-shaped globe snapshots with a 10-second heartbeat to the authenticated state endpoint. The Rust/WASM shell now includes upstream-compatible email sign-in/sign-up flows so browser sessions can authenticate before state sync and globe-command polling. Globe commands are now queued per authenticated user and tab session, drained through the upstream polling contract, and resolved to the most recently active browser session. The JSON-RPC MCP server now exposes active-session discovery and upstream-style `pan_globe`, `focus_entity`, `toggle_layer`, and `set_timeline` command queueing with Bearer API-key authentication. Primitive rendering now uses upstream-style point/billboard/label collections behind the narrow Cesium bridge, including automatic SVG dot billboards, depth-test policy, distance display conditions, batch reconciliation, declarative manifest render options, Cesium picking, Rust-owned entity selection details, and hover/selection highlighting. Labels follow upstream behavior by appearing only for hovered or selected entities. Globe-command validation now mirrors the upstream SEC-04 command union, identifier bounds, coordinate ranges, timeline values, bbox shape, and typed filter values. The upstream client filter engine now has a direct Rust translation including JavaScript coercion, empty-filter, missing-definition, and AND semantics.
- MCP browser relay, per-session catalogs, dynamic plugin tool execution, Redis-backed command queues, geocoding/proximity/regional analytics tools, prompts, and Streamable HTTP transport details remain incomplete.
- Marketplace JWT grant/callback/PKCE/credential encryption, verified-registry trust stamping, sideload/update checks, and complete CORS behavior remain incomplete.
- Cloud tenant provisioning, workspace/instance/tier synchronization, cross-service nonce validation, setup-token completion, JWT/JWKS ticket issuance, organization/admin Better Auth plugin surfaces, and rate limiting remain incomplete.
- Alert event read endpoints, auth revoke/keys verify/setup status, feedback, GlitchTip tunnel, agent publish/stream, camera extract/proxy/iframe/stream/test, and several system endpoints are absent or partial.
- The scaffold still uses invented `core.earthquakes`/`core.iss` channel identifiers for live local ingestion; upstream production data channels are primarily external data-engine plugins.
- PostgreSQL-backed integration tests, frontend parity tests, load tests, security tests, and end-to-end browser validation are not yet complete.

Do not make this repository public until these gaps are closed or explicitly accepted and the full parity validation passes.
