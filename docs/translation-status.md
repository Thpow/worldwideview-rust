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
- Repo-ready external data-source package loading with GeoJSON, JSON, CSV, KML/KMZ, ArcGIS FeatureServer, generic GeoRSS, GDACS RSS, NDBC XML, UNESCO XML, GDELT event archives, RSS news, Yahoo Finance news/chart/options normalization; curated trading/news/core source packages plus generated ArcGIS/Socrata/USGS/OpenDataSoft/CKAN catalogs (26797 total packages) are discoverable as plugin manifests and optionally polled.
- Source-package presentation is integrated end-to-end: all catalog packages have unique human-readable display names plus semantic billboard icon, color, scale, tint, and clustering metadata carried through the manifest schema, declarative renderer, Rust/WASM fallback, and Cesium primitive bridge.
- Camera adapter registry with caching plus Caltrans, GDOT, TfL, 511NY, WSDOT, NCDOT, and OSM surveillance adapters.
- Stateless JSON-RPC MCP foundation with initialize/ping/tools-list/resources and server-side entity query tools.
- Initial maximum-Rust browser shell: entity state, websocket reconciliation, layer counts/status UI, rendering decisions, and Cesium entity update orchestration now run in Rust/WASM; JavaScript is limited to Cesium viewer construction and primitive interop.
- Mobile camera HUD now follows the upstream compact notch behavior with collapsed initial state, tap expansion, and LAT/LON/ALT/HDG/FPS-only mobile fields.
- Mobile HUD navigation now exposes the upstream horizontally scrolling regional presets and time-window controls, wired into the same camera/time-range behavior as desktop.
- Floating image streams now provide upstream-style wheel zoom, drag panning, pinch zoom, zoom indication, and reset controls.
- HLS floating streams now use the upstream playback model: native HLS where supported and vendored hls.js with worker/low-latency playback elsewhere.
- Panel toggle controls now expose the upstream active-filter count badge and the floating image refresh timer is registered once instead of being recreated by UI renders.
- Bottom panel manager now follows the upstream dock/shell/resize contract for the Timeline panel, including floating pill state, 120 px minimum height, viewport-bounded resizing, close behavior, and sidebar bottom offset.
- Marketplace redirects now use the upstream HTTP 302 contract rather than axum’s default 303 responses.
- Floating image and MJPEG-style streams now refresh with the upstream ten-second cache-busting cadence.
- Floating stream content now follows upstream stream utility decisions more closely: tagged URL cleanup, HLS detection, known-platform iframe promotion, YouTube embed conversion, opaque-origin sandboxing for proxied iframe HTML, and camera proxying for image/video sources.
- Desktop and mobile panel visibility now follow the upstream Zustand contracts: edge toggle arrows, independent mobile left/right panels, selection glow clearing, responsive width constraints, and resize-aware rendering.
- Floating windows now include upstream touch interaction parity for drag and resize in addition to mouse handling, including gesture cancellation and minimum-size enforcement.
- Marketplace connection and installation transport are now substantially translated: PKCE connect/callback cookie flow, AES-256-GCM/PBKDF2 credential storage, credential-aware marketplace status, HS256 marketplace grant tokens, safe redirect allowlists, install-redirect validation/pending semantics, cached marketplace ticket exchange, and credential-rejected error propagation. Verified-registry trust stamping remains fail-safe unverified rather than signature-verified.
- Personal API-key management and the connect-agent helper are now translated in the Keys tab, including key listing, creation, one-time token reveal/copy, inline revoke confirmation, max-three disablement, endpoint/mcpServers/manual authorization copy fields, generated MCP setup brief, and Claude Code coming-soon treatment.
- The API Keys sidebar tab is now translated for Google Maps and NASA FIRMS service keys, including browser-local persistence, visibility toggles, debounced/manual server verification, per-key status/error treatment, clear-all behavior, reload notification, and upstream user-key header propagation across frontend API requests.
- The feedback dialog is now translated into the Rust/WASM frontend with upstream categories, description validation, reproduction steps, diagnostic-log opt-in, remembered email, image upload previews/removal, browser screen capture through narrow JavaScript glue, payload submission, error recovery, and post-submit reset semantics.
- MCP orientation prompts are now translated, including session/camera-aware `orient-globe` guidance and the step-numbered `investigate` workflow exposed through standard `prompts/list` and `prompts/get` methods.
- MCP area investigation is now translated as a compound geocode/plugin-match/region-query/camera-pan workflow with entity caps, truncation metadata, deterministic summaries, and session-absent behavior.
- MCP geocoding is now translated with exact Nominatim normalization, bounded result limits, per-user throttling, process-local 24-hour caching, global request spacing, and upstream `flyTo` command semantics including optional bounding boxes.
- MCP static tool coverage now includes camera fly-to control, proximity search, regional analytics, globe session/layer context, and authenticated favorite list/save/update/remove operations in addition to the existing query/filter/timeline/browser-relay tools.
- Cloud organization tier governance is now translated, including the pure deferred-lock policy, rank/effective-tier semantics, paid-through floors, serializable tier evaluation, owner-workspace lock/release cascades, service tier lookup, signed tier synchronization, and idempotent deadline sweep summaries.
- Cloud setup activation is now translated, including one-time SHA-256 setup-token validation and atomic consumption, organization/email disclosure, 8–128 character password bounds, upstream-style minimum-strength checks, credential-account repair/update, and email verification activation.
- Cloud account provisioning is now translated behind cross-service HMAC authentication, with atomic user/credential/organization/owner-membership/setup-token creation, existing-account repair, idempotent convergence, 24-hour hashed setup tokens, and incomplete-provisioning conflict semantics.
- Workspace instance management is now translated behind cross-service HMAC authentication, including user/email membership lookup, validated subdomain creation, owner membership creation, deletion, setup-status inspection, tier updates, and non-cloud internal workspace fallback semantics.
- Marketplace plugin update UX is now translated with manual update checks, per-plugin versioned updates, update-all batching, busy/disabled states, reload notices, and reinstall-backed version advancement.
- Camera extraction, JSON proxying, iframe proxying, binary stream proxying, and endpoint testing are now translated behind session auth, with DNS-pinned outbound requests, private-IP rejection, manual redirects, response-size limits, upstream status propagation, Baltic Live Cam host validation, and mixed-content-safe stream headers.
- Cross-service HMAC authentication is now translated with exact canonical-string construction, five-minute timestamp validation, constant-time signature comparison, durable PostgreSQL nonce replay protection, in-process fallback, and the previously unauthenticated `/api/service/ping` contract is now signature-gated.
- GlitchTip envelope-tunnel diagnostics are now translated, including server-side DSN composition, plain-text envelope forwarding, and upstream rejection propagation. Build identification was already present in the public-data route group.
- Browser agent-bus subscription now dispatches upstream fly/face/layer/entity actions into the Rust/WASM command surface when explicitly enabled; server SSE uses upstream default `data:` message semantics. Agent publish/SSE streaming and public feedback forwarding routes are now translated, including per-user action isolation, upstream action validation, connection retry/heartbeat semantics, feedback type/body validation, size limits, and webhook error mapping.
- Marketplace update inspection, disabled built-in plugin discovery, and development sideload validation routes are now translated, including upstream trust stamping, built-in version exclusion, marketplace version comparison, and manifest validation.
- Plugin websocket ticket-auth negotiation is now translated with first-message auth, welcome-gated subscriptions, three-second auth timeout, no-credential fallback, configurable ticket-auth plugin IDs, and the upstream `/api/auth/ticket` missing-credential contract.
- Floating image/video stream windows are now translated with Rust-owned stream state, image popouts from intelligence properties, draggable headers, resizable frames, close controls, and iframe/video/image container variants.
- Selected-entity intelligence now uses the upstream heuristic dynamic property renderer in Rust, including tagged datetime/url/image/video values, URL detection, image previews, long-text blocks, and boolean formatting.
- Hover intelligence cards are now translated with Rust-owned hover state, cursor clamping, plugin identity, position/time/motion/type fields, and synchronized Cesium hover highlighting.
- The right-side Data Configuration panel is now structurally translated with Intel, Filters, Config/Overlay, and Alerts tabs; cache controls affect dynamic-plugin hydration/storage TTLs, polling overrides affect subsequent plugin schedules, and experimental/cache state is Rust-owned.
- Marketplace plugin management now has a translated sidebar surface with installed-plugin status, trust badges, enable/disable hot lifecycle handling, and uninstall actions backed by the Rust API.
- Layer and inactive-source catalog search are now translated, with catalog matches capped at 200 rows to keep the 27,039-source registry responsive.
- GeoJSON import is now translated into Rust/WASM with upstream-compatible normalization for FeatureCollections, Features, bare geometries, and lat/lon object arrays; imported layers render as independent point layers and can be deleted.
- Favorites are now translated end-to-end with PostgreSQL-backed persistence, sidebar accessible/inaccessible grouping, selection, deletion, and entity-detail star toggling.
- Upstream-style layer/imagery sidebar tabs, view modes, imagery-provider fallback semantics, graphics settings, OSM-buildings lifecycle, weather overlay plumbing, cookie/localStorage persistence, and unified Rust-owned map configuration are implemented; runtime activation can start inactive source packages without a server restart.

- Data-configuration behavior is tightened to upstream semantics: timeline data-highlight segments honor their experimental-feature toggle immediately, and editing an enabled dynamic layer polling interval reschedules subsequent plugin fetches.

- Marketplace bridge and camera stream CORS behavior now follows upstream contracts: origin-reflecting marketplace preflights with private-network support plus exact stream preflight/cache headers.

- Upstream fixed-window rate limiting is now translated for sensitive API surfaces with shared per-policy state, rightmost-proxy client-IP extraction, trusted-header override support, exact 429 JSON semantics, and Retry-After headers across marketplace, camera proxy, feedback, API-key, MCP, globe-command, relay, and OSM-search routes.

- Cloud provisioning setup links now use the upstream absolute instance-base-url contract, honoring tenant-domain overrides, configured app URLs, forwarded host/protocol, loopback HTTP, and Host-header fallback rather than returning relative setup paths.

- Data-configuration shell interaction now follows upstream more closely: the feedback action remains pinned below all tabs instead of living only inside Overlay, and horizontal tab-strip wheel scrolling is translated.

- Dynamic plugin bottom-panel hosting now has a direct component bridge foundation: enabled plugins exposing `getBottomPanelComponent` appear in the bottom-panel dock, and their React components render through a narrow vendored React/ReactDOM interoperability host while Rust retains panel state.

- Plugin-provided entity detail components now take precedence over the generic dynamic property renderer through the same narrow React host bridge, matching the upstream Intel-tab contract.

- Plugin-provided settings components now render inside their active-layer configuration cards through the React host bridge, matching the upstream Overlay-tab extension point.

- Plugin component props now cross the WASM/JS boundary as JSON text and are parsed back into plain JavaScript objects, browser-validated to preserve `pluginId` and `enabled` values.

- Dynamic plugin component rendering is isolated with the upstream PluginErrorBoundary contract: render crashes are logged and null-rendered without taking down the globe shell.

- Active-layer configuration cards now implement the upstream highlighted-layer red border/glow and click-to-clear behavior.

- Dynamic plugin `requiresConfiguration` contracts now control whether enabling a layer focuses the Intel tab or the configuration Overlay tab, matching upstream layer-toggle behavior.

- Selected-entity intelligence actions now include upstream Face, Go To, and camera Lock controls, including plugin selection-behavior fly-to distances and exact face-towards camera transform semantics.

- Camera Lock now uses the upstream moving-reference-frame implementation: it establishes a heading-relative transform at the entity, eases the camera to a 150 m local offset, preserves manual orbiting, and releases the transform when unlocked.

- Selected-entity intelligence now uses the upstream inline entity header with a favorite toggle; the legacy duplicate raw-JSON details overlay was removed so selections no longer leak debug text over the globe.

- Entity selection now renders the upstream corner-bracket selection anchor through a Cesium callback-tracked position, hiding it while the camera is locked to the same entity.

- Intelligence entity properties now match upstream latitude/longitude separation, conditional altitude display, browser-locale timestamp formatting, and the click-to-toggle UTC timestamp behavior.

- Hover cards now use browser-locale timestamps, upstream sanctions/conflict-zone contextual properties, severity coloring, entrance animation, and the click-for-details footer hint.

- Entity rendering now applies upstream plugin color overrides and custom layer colors after plugin `renderEntity` resolution, before primitive synchronization.

- The no-selection intelligence state now renders an upstream-style highlighted-layer panel with plugin metadata, optional sidebar components, and legend/color entries reflecting configured overrides.

- Highlighted-layer legends now support upstream color picking, reset-to-default, per-entry select-filter toggling, inactive-state opacity, and immediate entity re-rendering through plugin settings.

- Dynamic plugin globe components now mount inside the Cesium container with upstream `{ viewer, enabled }` props, lifecycle cleanup, layer-enable updates, and persistent React roots.

- PluginContext settings and mutable fetch time ranges now follow upstream: browser plugins can read live per-plugin settings through `getPluginSettings`, and manual/scheduled fetches update the plugin context time range before invoking `fetch`.

- Dynamic plugin polling now uses cancellation generations so changing a polling interval invalidates the previous timer chain instead of leaving overlapping fetch loops.

- PluginContext environment and engine URLs now follow upstream more closely: server `NEXT_PUBLIC_WWV_PLUGIN_*` variables are injected into browser plugin contexts with the prefix stripped, and `apiBaseUrl`/`getEngineUrl` derive HTTP(S) base URLs from the resolved plugin websocket stream URL.

- Globe interaction now follows upstream picking more closely: click resolution uses front-to-back drill picking plus a 20 px screen-space proximity fallback that understands collapsed hubs and expanded spider-stack offsets, while hover uses cheap native picking with a 60 ms debounce, camera-drag suppression, pointer cursor updates, and live position updates.

- Bottom-panel lifecycle now follows upstream more closely: closing panels remain mounted through the 400 ms exit transition, plugin components receive `enabled: false` while closing rather than unmounting immediately, and reopening cancels the stale unmount path.

- Header parity now includes the upstream brand lockup with logo, hub link, alpha badge, geospatial-intelligence subtitle, and a synchronized desktop time-window selector that refreshes dynamic plugins on changes.

- Dynamic plugin host-globals pantry now exposes upstream-compatible `__WWV_HOST__` entries before bundle evaluation: vendored React 19/ReactDOM/jsx-runtime, Cesium, zustand, SDK tagged-property and SVG-icon helpers, a bridge-backed plugin-manager surface, local engine URL globals, and a minimal CameraStream host component.

- Timeline time labels now use upstream browser-locale `toLocaleTimeString`/`toLocaleDateString` formatting through a narrow format bridge rather than fixed UTC-shaped Rust formatting.

- Header region presets and data-configuration tabs now translate upstream overflow-wheel behavior, mapping vertical wheel input into horizontal scrolling with passive listening disabled.

- The desktop header now exposes the upstream Keys & Access modal, reusing the single wired keys panel instance inside the modal and restoring it to the sidebar on close so personal-key and service-key state remain intact.

- Plugin icon fallback and filter-section headers now follow upstream PluginIcon structure more closely: image and emoji icons pass through while unresolved ASCII/missing icons render an inline Lucide-style package SVG instead of leaking text or using a divergent emoji fallback.

- Header theme and time-window controls now use upstream-style custom header dropdowns with active-option state and chevron buttons instead of native select elements.

- Plugin icon resolution now uses a vendored Lucide icon dataset with upstream exact-name matching, size/color SVG generation, emoji pass-through, image URL support, and Package fallback semantics.

- Header theme controls now mirror upstream Lucide theme icons, icon-only theme buttons, SVG chevrons, and theme-before-time control ordering.

- The PluginManager host-global contract now mirrors upstream managed-plugin shape, enabled/entity snapshots, lifecycle toggles, manual fetches, manifests, cache-age configuration, enabled aggregation, and teardown behavior.

- Dynamic plugins now receive a reactive Zustand host-store mirror synchronized from Rust state, including entities, layers, timeline, filters, selection, plugin settings, map/data configuration, favorites, and seeder health.

- Dynamic plugin host globals now expose vendored Resium 1.24 wired to the host React, ReactDOM, and Cesium instances rather than an empty compatibility object.

- The host store now exposes a Rust-backed floating-stream creation bridge so plugin camera components can pop streams out into the application-owned floating-window system.

- Plugin host-store floating-stream removal and geometry updates now round-trip through Rust state instead of mutating only the JavaScript mirror.

- Regional camera-preset controls now include upstream Lucide globe icons and compact flex layout.

- The signed-in sign-out control now includes the upstream Lucide logout icon treatment.

- PluginManager entity snapshots now expose upstream-compatible Date object timestamps rather than raw serialized timestamp strings.

- Host-store plugin settings and polling intervals now round-trip through authoritative Rust state, including dynamic-plugin poll rescheduling.

- The vendored browser globe engine now uses Cesium 1.143, matching the upstream package-lock version and improving compatibility with Resium 1.24 host components.

- The Rust/WASM shell now exposes an AI Options Intelligence tab with live market confirmation, ranked option signals, thesis, catalysts, confidence, and recommendation-only framing synchronized from the server intelligence API.

- Autonomous execution architecture now converts ranked AI signals into defined-risk single-leg option order decisions with confidence gating, per-trade/daily premium limits, open-position caps, duplicate-signal protection, immutable in-memory audit events, authenticated execution endpoints, and autonomous paper execution by default. Live Robinhood execution now uses official Trading MCP OAuth/PKCE, encrypted persistent token storage, MCP account/portfolio/chain/instrument/quote selection, review-before-place validation, idempotent order placement, and automatic autonomy activation after an explicit user connects an agentic account; live trading remains impossible until the user completes Robinhood OAuth.

- AI-first market intelligence now has a server-side polling foundation: live ETF quote collection, configurable global/business/government RSS ingestion, keyword-impact classification, correlation against recent geospatial events, ranked options-oriented signals, and recommendation-only Robinhood-compatible intent payloads at `/api/ai/market-intelligence`, `/api/ai/options-signals`, and `/api/ai/robinhood-intents`.

- The upstream `wwv-ci-probe` plugin ecosystem CI tool is now translated as `crates/wwv-ci-probe` (`wwv-probe` binary): `seeder` polls Redis `data:<name>:live` with the upstream one-second cadence and payload-shape validation, `ws` subscribes to the engine `/stream` socket and waits for a matching `data` message, `id-contract` enforces the ADR-0002 kebab-case seeder name contract, and the 0/1/2 exit-code semantics plus stdout/stderr message contract are preserved.


## Validation performed

- `cargo fmt --all --check`, `cargo check --workspace`, `cargo test --workspace`, `cargo check -p wwv-web --target wasm32-unknown-unknown`, `cargo build -p wwv-web --target wasm32-unknown-unknown --release`, and `python3 tools/check_wasm_bridge.py` pass locally; GitHub Rust CI has passed on recent pushes.
- Browser smoke validation showed the Rust/WASM shell rendering 206 earthquake entities plus one ISS entity through the Cesium bridge with live websocket state.
- PostgreSQL smoke validation performed against `postgres:17-alpine` in Docker: schema migration, sign-up/session lookup, API-key create/list/authentication, favorites persistence, entity-route 401s without auth, and MCP initialize/tools-list succeeded.

- Cesium viewer initialization now translates upstream request-render scheduling, terrain depth testing, exact tilt/zoom input bindings including Ctrl-drag tilt, touch manipulation factors, and render-error diagnostics.

- Mobile HUD parity now includes the upstream separate collapsible camera-stats notch with compact latitude, longitude, altitude, heading, and FPS rows while desktop retains the full camera statistics panel.

- Physical 3D borders and labels now follow the upstream low-level `useBorders` architecture: `/borders.geojson` is parsed into batched asynchronous wall primitives plus one label collection, exposed as the built-in Borders & Labels layer.

- Camera frustum rendering now follows the upstream `frustumGeometry`/`FrustumRenderer` math: camera entities with heading/azimuth metadata produce four glowing apex-to-corner polylines with default FOV, pitch, altitude, and range fallbacks plus stale-line cleanup.

- Satellite selection now follows upstream `useSatelliteFrustum`: selected satellite or surveillance-satellite entities render a moving nadir-oriented sensor-footprint cone with altitude-derived radius and plugin-specific cyan/red coloring.

- Layer trust, local-plugin, freshness, and seeder-health badges now use the upstream delayed portal tooltip interaction (300ms hover/focus trigger, fixed above-target positioning, and fade-in animation) rather than relying only on native `title` hints.

- Dynamic plugin stream routing now implements the upstream local-engine discovery contract: localhost `/manifest` probing with timeout/retry semantics, per-plugin local/cloud split routing, blocklist bypasses, declared `streamUrl` precedence, cloud fallback URL normalization, and resubscription when resolution changes.

- Plugin stream lifecycle edge cases now match upstream more closely: BFCache cleanup clears stable/auth timers, superseded socket-close events cannot schedule duplicate reconnects, cleanup clears auth timers, `wwDebugConnections` exposes the upstream connection matrix, and camera frustums accept cardinal direction strings.

- `tools/browser_smoke.py` validates the live browser shell through Chrome DevTools Protocol: boot dismissal, WASM/Cesium bridges, grouped layers, tab switching, graphics settings, layer toggles, search suggestions, AI/cache tabs, manifests/config APIs, resize/timeline controls, and absence of page errors.

- Re-enabling server-backed layers now resubscribes on the main websocket, immediately restoring a current layer snapshot instead of waiting for the next ingestion cycle.

- `tools/api_smoke.py` validates core unauthenticated server endpoints: health/readiness, manifests, catalog, entity summary, earthquake/ISS proxies, build metadata, public engine config, and weather layer metadata.

- `tools/load_smoke.py` performs a light concurrent read-endpoint load validation and currently passes 80 mixed requests with zero failures locally.

- `tools/security_smoke.py` validates unauthenticated access control on protected entity/MCP/execution/alert APIs and confirms public config/static serving do not expose obvious secret material.

- `tools/auth_smoke.py` performs an end-to-end PostgreSQL-backed Better Auth flow: email sign-up, session lookup, authenticated entity search, sign-out invalidation, protected-route rejection, fresh sign-in, and cleanup sign-out.

- `tools/mobile_smoke.py` validates a 390px mobile viewport through CDP: mobile HUD substitution, collapsed/expanded tap behavior, compact timeline sizing, hidden desktop-only controls, entity rendering, boot completion, and absence of page errors.

- The MCP endpoint now exposes upstream-shaped GET/POST/DELETE streamable-HTTP methods with `X-Accel-Buffering: no`, `Cache-Control: no-cache, no-transform`, and authenticated stateless GET/DELETE behavior.

- Optional `REDIS_URL` support now uses upstream-shaped Redis keys and semantics for globe state snapshots, active-session sorted sets, stale-session cleanup, command queue RPUSH/EXPIRE, and atomic LRANGE/DEL draining, with in-memory fallback for local development; `crates/wwv-server/tests/redis_globe.rs` validates the Redis round trip when Redis is available.

- MCP per-authenticated-key Redis sliding-window rate limiting (120 requests/minute), upstream-shaped 429 JSON-RPC errors with `Retry-After`, Redis geocoding cache/per-user rate limits, and Redis-backed global Nominatim throttle behavior are now translated with in-memory local-development fallbacks.

- Browser-published MCP plugin catalogs now use upstream `mcp:catalog:{userId}:{sessionId}` Redis keys, 120-second expiry, 64 KiB payload rejection, and catalog shape validation, with in-memory local-development fallback.

- Plugin MCP tool relay now uses upstream Redis keys and semantics: session-scoped invocation queues with 120-second expiry, ownership records with 300-second expiry, size-capped result lists, atomic queue draining, and bounded BLPOP result waits, with in-memory local-development fallback.

- `/api/auth/setup-status` now uses the upstream marketplace CORS bridge contract on GET and OPTIONS responses, including reflected origins, private-network access, and preflight cache headers.

- Better Auth JWT endpoints `/api/ba/jwks` and `/api/ba/token` are now translated with lazy Ed25519 key creation, encrypted private-key persistence, upstream-shaped JWKS responses, and 15-minute session JWTs.

- Better Auth session responses now expose upstream-style `set-auth-jwt` headers and `Access-Control-Expose-Headers` when a valid session is present; private JWKS keys are encrypted with `BETTER_AUTH_SECRET` (with legacy `ENCRYPTION_MASTER_KEY` decryption fallback).

- Better Auth secure-cookie behavior now derives the `__Secure-better-auth.session_token` name and `Secure` attribute from the configured HTTPS app URL, matching the upstream protocol-based cookie contract.

- Better Auth one-time-token generation/verification endpoints are now translated with upstream verification-row consumption, session restoration cookies, expiration behavior, and PostgreSQL persistence.

- Better Auth API-key plugin endpoints are now translated for creation, verification, lookup, listing, updating, deletion, expired-key cleanup, expiration validation, usage claiming, and default rate-limit state using the upstream PostgreSQL key table.

- The feedback dialog shell is now fully mounted with upstream feedback categories, guidance copy, validation counter, screenshot/upload controls, diagnostic-log consent, overlay dismissal semantics, and browser smoke coverage.

- Alert toast parity now includes upstream `role="status"` live-region cards, manual dismiss controls, unread-badge preservation, and the existing eight-second auto-dismiss lifecycle.

- GeoJSON import parity now includes upstream file/paste/custom-method tabs, drag-and-drop activation, browse keyboard semantics, file-derived layer names, overlay dismissal, and browser smoke coverage.

- Browser validation now includes a desktop/tablet/small-phone/phone viewport matrix covering HUD mode switching, mobile navigation, search visibility, timeline fit, sidebar pull-tab/open-state behavior, boot completion, live entity rendering, and page-error absence.

- Mobile header parity now preserves the upstream compact persistent search field while moving time-window and region controls into the mobile HUD/navigation surfaces.

- Better Auth organization core lifecycle parity now includes slug availability, organization creation with owner membership, member-scoped organization listing, active-organization session updates, active/full organization lookup, member listing, owner/admin update, owner delete, and authenticated smoke coverage.

- Better Auth organization invitation parity now includes owner/admin invite creation, duplicate/resend behavior, organization invitation listing, recipient pending-invitation discovery, accept-into-membership with active-organization switching, rejection, cancellation, and multi-user smoke coverage.

- Better Auth organization member-management parity now includes active-member and active-role lookup, owner/admin member-role updates, member removal by id or email, owner-protection rules, and multi-user smoke coverage.

- Better Auth admin-plugin parity now includes additive banned-user schema fields, admin-only user listing/creation/role updates, user session listing and revocation, ban/unban enforcement at sign-in, user removal, non-admin rejection, and authenticated multi-user smoke coverage.

- Better Auth core session/account parity now includes authenticated password changes, session listing, current-session marking, single/all/other-session revocation, password invalidation behavior, and smoke coverage.

- Better Auth admin edge parity now includes user lookup/update, admin password reset, permission checks, signed-cookie impersonation/session restoration, admin-target impersonation protection, and smoke coverage.

- Full local validation now passes after PR44 lockfile integration: Rust workspace tests, WASM release build, bridge guard, API/load/security/auth/organization/admin smoke suites, desktop browser smoke, mobile smoke, and responsive viewport matrix.

- Better Auth core account utility parity now includes authenticated profile name/image updates, linked-account listing, password verification, health `ok`, and upstream exact password-change session rotation/cookie replacement semantics.

- Accessibility parity now includes upstream alert-rule enable/disable and delete aria labels plus local/unverified layer trust icon labels.

- Dense-rendering stack parity now includes upstream-style fading of entities outside the expanded spiderifier stack while preserving selected/hover highlight precedence.

- Static browser asset versioning now covers vendored Cesium, hls.js, the Cesium bridge, application JavaScript, and stylesheet URLs so engine/bridge upgrades cannot be masked by stale cache entries.

- Entity primitive lifecycle parity now includes upstream initial hidden state, auto-SVG base-color preservation, and motion reset on every entity update so stale extrapolation cannot survive source refreshes.

- Dynamic clustering trigger parity now follows the upstream 15 percent camera-altitude pre-update rebuild rule instead of waiting for camera move-end events.

- Interaction accessibility parity now includes upstream search-result `scrollIntoView({ block: "nearest" })` behavior, while model LOD uses the upstream ten-frame pre-update cadence and direct billboard restoration semantics.

- Imagery-provider parity now includes upstream direct Bing Maps provider selection when a public Bing key is configured, including culture propagation and tiered Google/ion/OSM fallback without a key.

- Google Photorealistic 3D Tiles bootstrap parity now includes user-key precedence, environment-key exposure, upstream tileset options, initial-tiles activation, and OSM fallback when a stored Google 3D selection cannot load.

- Startup base-layer resolution now follows the upstream stored-choice/public-Google-key precedence exactly before the imagery manager applies fallback behavior.

- Dynamic plugin `disableDefaultRendering` layer configuration now suppresses the core primitive/cluster entity stream while preserving plugin-provided globe components.

- Globe command consumption now filters malformed commands and matches upstream camera dispatch semantics for pan, flyTo bounding boxes/defaults, and unsupported entity-id-only focus.

- Plugin detail/sidebar React roots are now explicitly unmounted before intel-panel replacement, matching upstream component lifecycle cleanup.

- Globe command validation is now shared across browser/server boundaries, Redis drains revalidate queued commands, session IDs use the upstream gate, and SSE emits upstream per-command frames.
- Globe command/state edge parity now includes demo-edition guards, in-memory queue revalidation, 30-second snapshot expiry, immediate first SSE drains, and upstream-independent keepalive emission.
- Globe state snapshots now serialize `currentTime` with upstream JavaScript ISO millisecond/`Z` formatting.
- Globe state layer snapshots now use upstream camelCase keys and omit unset optional freshness/budget fields.
- Globe state synchronization now uses upstream resetting 500ms debounce semantics and includes camera/timeline state changes.
- MCP catalog publishing now enforces upstream demo gating, strict namespaced tool-entry validation, and exact success response shape.
- MCP relay edge parity now includes demo guards and upstream 36-character request-id validation/error separation.
- Oversized MCP tool results now follow upstream relay rejection status semantics.
- MCP catalog validation errors now preserve upstream field-specific response messages.
- MCP invocation polling now enforces upstream tier-aware per-key/user Redis sliding-window budgets with retry-after responses.
- MCP catalog/result routes now enforce upstream pre-parse byte caps and malformed/non-object JSON errors.
- MCP relay ownership rejection now preserves the upstream exact error string.

- Plugin websocket interop now supplies upstream-style Date-valued existing entities to custom mappers and preserves numeric/missing entity timestamps through the shared wire model.

- Plugin lifecycle parity now includes duplicate registration rejection, persistent cache invalidation on unregister, and upstream expired-memory-cache eviction.

- Manifest validation now rejects upstream-invalid local-data names, types, and `..` traversal paths.

- Playback progression now uses upstream high-resolution frame deltas, scrub reconciliation, speed scaling, and end-of-range pause semantics instead of fixed 100ms assumptions.

- Timeline scrubbing now uses the upstream fractional 0–1 range contract with 0.001 stepping.

- Runtime edition resolution now follows upstream WWV_EDITION precedence, exposes the edition to plugin contexts, and preserves cloud/demo distinction.

- Demo edition timeline behavior now replaces playback-mode controls with the upstream history-unavailable notice and disables playback controls.

- Build metadata now reports the exact resolved local/cloud/demo edition.

- Demo edition auth gating now matches upstream for plugin tickets and camera proxy routes when auth is disabled.

- Demo edition history controls now remain available for upstream demo/admin roles while staying hidden for regular demo users.

- First-run admin auto-seeding now follows the upstream environment fallback and assigns `demo-admin` on demo or `admin` otherwise.

- Setup status now uses exact runtime edition precedence and enables demo plugin management when the upstream admin-secret fallback is configured.

- Demo marketplace management now uses upstream admin-role authorization and marketplace JWT fallback semantics.

- Demo login now seeds the exact upstream demo-admin account shape from `WWV_DEMO_ADMIN_SECRET` before credential authentication.

- Health and readiness probes now expose upstream check matrices, degraded/unhealthy status separation, and edition/timestamp response shapes.

## Known parity gaps

- Complete edge-case frontend parity and browser parity tests remain incomplete, especially dense-data interaction behavior, plugin-specific rendering modules, exact animation timing, accessibility/focus behavior, and mobile viewport coverage. The core shell, state slices, rendering primitives, clustering/spiderfying, playback/timeline sync, camera actions, search, selection anchors/trails, model promotion, physical borders, camera frustums, satellite sensor cones, dynamic plugin components, marketplace lifecycle, resizable panels, and mobile HUD are now translated.
- Dynamic ES-module bundle plugins execute through deliberate browser-hosted React/Cesium interop rather than an embedded Rust JavaScript runtime; Rust/WASM remains authoritative for state. Redis-backed globe state/command queues are translated behind optional `REDIS_URL`; remaining production gaps are exact Streamable HTTP framing/session edge behavior and exhaustive deployment hardening. MCP prompts, geocoding, proximity, regional analytics, and GET/POST/DELETE streaming headers are now translated.
- Better Auth is structurally translated for email sign-in/sign-up/session/sign-out plus API-key/session-backed endpoints, but the complete upstream catch-all surface, organization access-control/team plugin surfaces, remaining ban/role access-control edge cases, exact member authorization matrices, exact invitation email-delivery hooks, and some exact cookie/CORS edge behavior remain incomplete.
- Marketplace sideload/update checks and route CORS behavior are now structurally translated, including setup-status preflight/private-network behavior; remaining work is exhaustive behavioral verification against a live marketplace deployment.
- Upstream production data-engine architecture is not yet fully reproduced: local ingestion uses native earthquake/ISS channels plus an additive external-package runtime, while upstream primarily uses external data-engine plugins.
- PostgreSQL-backed auth integration, browser shell parity, API, load, and security smoke harnesses now exist and pass locally; broader load profiles, deeper accessibility/browser matrices, comprehensive security review, and exhaustive end-to-end parity coverage remain incomplete.

Do not make this repository public until these gaps are closed or explicitly accepted and the full parity validation passes.
- Translated the upstream login/setup surfaces into the Rust/WASM shell, including safe post-login redirects, first-run manual admin creation, setup-page auto-seeding, cloud token validation/activation, atomic provisioned-user updates, and upstream auth-page copy/styling.
- Translated the upstream deny-by-default proxy auth gate, including static/public API allowlists, cookie-presence session admission, protected API 401 responses, first-run setup redirects, login redirects, and demo-edition bypass.
- Translated cloud tenant proxy enforcement, including subdomain extraction, 60-second workspace resolution caching, workspace-not-found responses, suspended/locked redirects, apex hub redirects, and the Rust/WASM locked-workspace surface.
- Translated legacy NextAuth credential migration, including the legacy users table contract, password-verified Better Auth user/account creation, demo-admin short-circuiting, idempotency, and the exact login retry/error states.
- Translated the marketplace connect-status surface, including success, state-mismatch, missing-verifier, token-exchange, encryption, unknown-error, retry, and back-to-globe states.
- Replaced the temporary structural password heuristic with the zxcvbn entropy estimator, preserving upstream 0-4 scoring, minimum-score enforcement, and feedback composition.
- Aligned auth security edge behavior by disabling demo-edition self-registration and matching Better Auth session-cookie lifetime plus production secure-cookie defaults.
- Translated Better Auth mutation origin enforcement, including trusted-origin resolution, edition-aware same-host behavior, missing/null-origin rejection, and cross-site navigation login protection.
- Translated Better Auth signed session-cookie values, HMAC verification, seven-day cookie lifetime propagation, and secure-cookie-aware tier session resolution.
- Aligned Better Auth email sign-up/sign-in edge behavior, including demo signup rejection, password length errors, duplicate-account status, callbackURL validation, redirect metadata, and Location headers.
- Translated Better Auth rememberMe session behavior, including one-day non-persistent sessions, signed dont_remember cookies, seven-day remembered sessions, and sign-out cleanup.
- Aligned Better Auth session token generation, cache-prevention headers, and get-session response shape with upstream session metadata.
- Translated Better Auth session request metadata capture, including default x-forwarded-for handling, development localhost fallback, and user-agent persistence.
- Translated Better Auth scrypt credential hashing with NFKC normalization and upstream salt:key encoding while preserving legacy bcrypt verification for migration.
- Aligned Better Auth get-session POST rejection and added executable scrypt/bcrypt credential-hash compatibility coverage.
- Translated the organization get-invitation endpoint, including recipient authorization, pending/expiry validation, organization metadata, and inviter membership checks.
- Translated organization permission checks with Better Auth default owner/admin/member access-control statements and active-organization membership errors.
- Translated Better Auth session refresh/update-age behavior, including remembered-cookie renewal, dont-remember bypasses, and disableRefresh query coercion.
- Translated Better Auth catch-all 404 behavior so unknown `/api/ba` endpoints no longer fall through to the browser shell.
- Aligned full-organization lookup edge behavior, including slug precedence, missing-organization errors, active-org clearing for nonmembers, member limits, and embedded invitations.
- Aligned organization set-active edge behavior, including empty-body active organization reuse, explicit-null clearing, missing-organization errors, and nonmember active-org clearing.
- Aligned organization member listing and role lookup contracts, including slug resolution errors, membership error codes, target-user role lookup, pagination, sorting, and filters.
- Aligned organization leave behavior, including required organization ids, exact owner counting, member-shaped responses, active-org clearing, and slug error wording.
- Aligned invitation lifecycle edge behavior, including role errors, owner invitations, unexpired pending reuse, invitation limits, cancellation authorization/responses, and rejection status/member shape.
- Aligned invitation acceptance transactional behavior, membership limits, organization validation, duplicate prevention, active organization updates, and member creation shape.
- Aligned session listing/revocation contracts, including active-session filtering, fresh-session enforcement, upstream session output fields, active organization metadata, and status response shapes.
- Added update-session rejection semantics and aligned update-user truthiness/input guards for immutable email and non-input role fields.
- Aligned disabled change-email and delete-user surfaces, including authenticated error behavior and callback not-found semantics.
- Translated password-reset disabled/request, callback redirect, single-use token consumption, credential repair, and password length behavior.
- Translated email-verification disabled/send behavior and HS256 token verification, including expiry, user lookup, verified updates, and callback error redirects.
- Updated auth/organization smoke harnesses for origin-enforced mutations and exact invitation cancellation responses; both end-to-end smoke suites pass.
- Aligned sign-out failure tolerance so session deletion errors do not prevent upstream success and cookie clearing behavior.
- Aligned organization member-role updates, including exact invalid-role details, sole-owner self-demotion prevention, direct member responses, and expanded organization smoke coverage.
- Aligned organization member-removal owner protections, permission ordering, exact comma-role owner counting, and owner-removal smoke coverage.
- Aligned admin user listing search, filter, sort, pagination, response omission, and database-error fallback behavior, with updated admin smoke coverage.
- Aligned admin user creation and role mutation with upstream optional passwords, exact invalid-role/missing-user failures, full response shapes, and unchecked administrative password hashing.
- Aligned administrative user updates and query validation with upstream exact role, password, email, ban-expiry, and invalid-search behavior.
- Aligned administrative ban and unban behavior with upstream target validation, default reasons, full user responses, and transactional session revocation.
- Aligned administrative password reset and user removal edge behavior with upstream length-only validation and missing-target failures.
- Aligned impersonation cookie signing, dont-remember preservation, session restoration, and admin-session payload behavior with upstream.
- Aligned admin permission evaluation with the upstream access-control matrix, session precedence, and unauthenticated failure behavior.
- Aligned banned-account sign-in behavior with upstream expiration auto-unban and exact denial messaging.
- Added upstream no-provider OAuth/account error surfaces for social sign-in, linking, token access/refresh, account info, and account unlinking.
- Translated the Better Auth default error page with upstream markup, sanitization, development rendering, and production redirect behavior.
- Aligned password-change length validation, administrative-strength bypass, and revoked-session cookie memory behavior with upstream.
- Aligned Better Auth sign-up and reset-password hashing with the upstream length-only behavior because the configured password validator is not invoked by Better Auth 1.6.
- Removed HTTP exposure of the upstream server-only Better Auth verify-password endpoint, preserving catch-all 404 behavior.
- Corrected the Better Auth production error redirect to upstream HTTP 302 semantics.
- Aligned sign-up missing-name validation with Better Auth schema error shape while preserving upstream length-only password behavior.
- Aligned Better Auth credential schema validation for sign-up/sign-in, including exact validation-error composition and sign-up image persistence.
- Removed the incorrect trusted-origin rejection from sign-up callback URLs because upstream only uses that value for verification links.
- Aligned change-password and reset-password schema validation with Better Auth composed validation errors.
- Aligned request-password-reset schema validation and admin list-users enum validation with exact Better Auth error composition.
- Aligned reset-password callback query validation, trusted-callback enforcement, and absolute redirect construction with upstream behavior.
- Aligned disabled change-email/delete-user schema validation ordering and exact composed errors with upstream Better Auth.
- Aligned send-verification-email and verify-email schema validation plus trusted callback enforcement with upstream Better Auth.
- Aligned generated Better Auth user, session, account, organization, and verification identifiers to upstream 32-character alphanumeric IDs.
- Aligned update-user record validation, sign-up validation issue ordering, and JavaScript UTF-16 password length semantics.
- Aligned email format validation with the exact zod v4 practical-email grammar used by Better Auth.
- Aligned organization update nested schema validation, including required data and exact field error composition.
- Aligned organization creation schema validation and nullability semantics with upstream zod optional/nullish behavior.
- Aligned organization slug-check and deletion schema validation, including upstream empty-slug semantics.
- Aligned organization member schema validation, nullable active-organization inputs, and current static cache-busting versions.
- Aligned organization invitation schema validation, email grammar, empty-role behavior, and invitation action validation.
- Aligned invitation lookup validation and the upstream user-invitation email-verification gate, including its unauthenticated/client-query errors.
- Aligned auth and persistence JSON timestamp serialization with JavaScript millisecond-precision Date output.
- Scoped dense-cluster grid groups by plugin id so separate layers do not merge into shared upstream stack keys.
- Extended JavaScript millisecond Date serialization across entity, websocket, camera, marketplace, AI, broker, and API-key wire surfaces.
- Aligned plugin stream data frames with the upstream snapshot-envelope contract while preserving native declarative-source item mapping.
- Aligned main engine-stream lifecycle behavior with upstream reconnect guards, BFCache freeze/restore handling, visibility recovery, and deferred-close protection.
- Translated the OAuth callback catch-all surface, including POST-to-GET redirection, media-type validation, database-backed state parsing, signed state-cookie enforcement, upstream error redirects, and no-provider behavior.
- Matched upstream search edge behavior for mouse-hover selection, empty-result Escape handling, zero-coordinate place details, and clearing prior entity selections before place navigation.
- Matched upstream email sign-in edge behavior for invalid-email errors, unvalidated callback redirects, and timing-safe dummy password hashing on missing credentials.
- Matched upstream revoke-session schema validation and empty-token no-op semantics, including exact null/missing-token validation failures.
- Matched upstream update-user behavior for ignored unknown fields and session-cookie renewal after profile mutation.
- Matched better-call validation ordering so malformed revoke-session bodies fail schema validation before authentication.
- Matched better-call validation-before-authentication ordering for password changes and update-session record validation.
- Matched upstream unlink-account validation precedence, optional-account schema behavior, and twenty-four-hour fresh-session enforcement.
- Matched upstream credential media negotiation, including form-encoded sign-up/sign-in bodies, exact unsupported-media errors, and invalid-JSON failures.
- Matched Better Auth router-level media parsing and trusted URL enforcement, including global callback/redirect validation before endpoint schemas.
- Scoped upstream form-CSRF enforcement to credential endpoints after schema validation while keeping router origin validation global.
- Matched upstream verify-email idempotence so already-verified users are not needlessly updated.
- Matched upstream trusted-origin wildcard segment semantics and custom-scheme matching rules.
- Matched upstream update-user atomic profile persistence and invalid-type failure behavior, including nullable images and empty internal-server-error responses.
- Matched better-call duplicate query-parameter arrays across session refresh, invitation lookup, user invitations, and OAuth callback validation.
- Matched better-call exact-method routing so unsupported Better Auth methods, including automatic HEAD/OPTIONS handling, return upstream empty 404 responses.
- Matched Better Auth admin query-validation ordering and duplicate-id array semantics before administrative authentication.
- Matched Better Auth organization query validation, duplicate filter arrays, invitation-list membership semantics, and unknown-query-key stripping.
- Matched disabled session-update/delete-user response shapes and unknown-field update-session semantics.
- Matched Better Auth delete-user callback and account-info query validation, provider disambiguation, and empty unauthorized response semantics.
- Matched API-key creation schema validation, server-only ordering, nullable remaining semantics, exact error messages, and fractional expiration precision.
- Removed HTTP exposure of the upstream server-only API-key verify and delete-all-expired endpoints, preserving catch-all empty 404 behavior.
- Matched API-key get query validation before authentication and standard session-middleware unauthorized shape on get/list/update/delete.
- Matched upstream change-password hash-before-verify ordering so invalid-current-password responses carry identical hashing cost.
- Matched API-key delete body schema validation before session middleware, including required keyId string errors.
- Corrected API-key update authentication to upstream getSessionFromCtx UNAUTHORIZED_SESSION semantics rather than sessionMiddleware shape.
- Matched API-key update body schema validation before authentication, including numeric/nullable field types and server-only permission rejection.
- Matched API-key list duplicate-query validation and sortDirection enum errors before session middleware.
- Matched API-key update name length validation to JavaScript UTF-16 semantics.
- Matched one-time-token verify schema validation and plain-message error shapes for invalid, missing, and expired sessions.
- Matched sign-in social schema validation before provider lookup, including union-collapsed provider errors.
- Matched link-social schema validation before session middleware on the no-provider surface.
- Matched get-access-token and refresh-token schema validation before authentication plus empty unauthorized responses.
- Matched api-key update userId coercion and matching-session acceptance semantics.
- Matched one-time-token verify expired-session cookie ordering.
- Matched api-key list numeric query coercion and integer validation semantics.
- Restored verify-password route with validation-before-session ordering.
- Matched admin endpoint zod schema validation before admin authorization.
- Matched sign-in email lowercase normalization for credential lookup.
- Trusted the request-host origin for callback validation like upstream baseURL resolution.
- Corrected admin ban-user and update-user validation field wiring.
- Matched stop-impersonating response shapes: empty unauthorized and message-only not-impersonating errors.
- Registered all upstream MCP data-query and filter tools with verbatim descriptions.
- Matched upstream MCP server instructions, resource registrations, and state template reads.
- Matched upstream MCP input schema field detail for data-query tools.


## MCP verification pass (0.292.x series, local commits pending push)

Verified against upstream source and corrected: plugin tool dispatch contracts (validateToolArgs verbatim messages, isError flags, not-active/timeout/enqueue shapes), static plugin catalog DB+filesystem scan, get_plugin_data top-level response contract with capturedAt/truncated/totalMatched, search_entities label-or-id match semantics, region query conditional truncation metadata and empty-store plugin_not_streaming, set_filter unknown-plugin warning, streaming plugin entity-type derivation from property keys, geocode rate-limit constant retryAfterMs, verbatim tool descriptions for all 22 base tools plus per-field schema descriptions, prompt registration descriptions, initialize/capabilities/serverInfo shape, and HTTP gate error shapes (401/403/429). Remaining open surfaces: zod-boundary rejection exactness (needs @modelcontextprotocol/sdk runtime behavior, unavailable), frontend rendering exactness, organization deeper flows.

## Remaining MCP parity gaps (mapped, not yet implemented)

- ~~Static plugin tools~~ (implemented in 03c394949): upstream `getStaticPluginTools` merges mcpTools declarations from enabled installed plugins (DB) and `public/plugins-local/*/plugin.json` into tools/list even without an active session; dynamic session-catalog tools override same-named static ones. Rust currently only exposes session-catalog tools. Dispatch for inactive static tools returns `{ error: 'Plugin not active in session', reason: 'no_active_session' }` upstream.
- Plugin tool input validation: upstream validates args against the catalog inputSchema BEFORE enqueueing the browser relay (validateToolArgs), 10-second relay deadline with graceful timeout message.
- ~~MCP input boundary validation~~ (implemented locally, pending push): upstream zod schemas reject invalid inputs inside the MCP SDK with `-32602` errors shaped `Input validation error: Invalid arguments for tool <name>: <zod v4 issue messages joined by newlines>`; replicated per-tool for all 22 base tools (lat/lon/alt bounds, identifier regexes/lengths, enum values, required fields, int/format checks) after fetching @modelcontextprotocol/sdk 1.30.x and zod 4.4.x sources. Unknown tools now produce `-32602 Tool <name> not found` matching the SDK.
- verify-email/organization deeper behavioral corners and frontend rendering exactness remain open verification surfaces.
- Rewrote find_nearby_entities to upstream proximity-service semantics including origin-entity centering.
- Matched upstream get_globe_context payload shape and investigate_area matching/prose.
- Matched upstream globe command tool session-first ordering and output texts.
- Rewrote favorites tools to upstream plain-text output contracts with live/stale status.
- Rewrote get_regional_analytics to upstream service semantics with groupBy breakdowns and grid clusters.
- Upstream plugin contract docs are now ported verbatim under `docs/upstream/` (avoids colliding with this repo's own `adr-NNNN` numbering): `adr-0001-decentralized-plugin-auth-and-ssrf-mitigation.md`, `adr-0002-seeder-exported-name-as-canonical-plugin-id.md`, `adr-0006-plugin-on-demand-compute-via-http.md`, `adr-0009-engine-direct-plugin-data-routing.md` (the `name` == plugin `id` contract enforced by `wwv create`/`wwv-probe id-contract`, plus the verified-registry auto-seeding decision implemented in `marketplace_routes.rs`) plus `data-engine-architecture.md` (§6 plugin ID contract, §7 WebSocket payload format), `marketplace-architecture.md` (sync, fresh-install seeding, submission flow — the contracts `marketplace_routes.rs` implements), and `cesium-rendering.md` (primitive sizing/clamping rules for plugin renderers).
