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


## Validation performed

- `cargo fmt --all --check`, `cargo check --workspace`, `cargo test --workspace`, `cargo check -p wwv-web --target wasm32-unknown-unknown`, `cargo build -p wwv-web --target wasm32-unknown-unknown --release`, and `python3 tools/check_wasm_bridge.py` pass locally; GitHub Rust CI has passed on recent pushes.
- Browser smoke validation showed the Rust/WASM shell rendering 206 earthquake entities plus one ISS entity through the Cesium bridge with live websocket state.
- PostgreSQL smoke validation performed against `postgres:17-alpine` in Docker: schema migration, sign-up/session lookup, API-key create/list/authentication, favorites persistence, entity-route 401s without auth, and MCP initialize/tools-list succeeded.

- Cesium viewer initialization now translates upstream request-render scheduling, terrain depth testing, exact tilt/zoom input bindings including Ctrl-drag tilt, touch manipulation factors, and render-error diagnostics.

- Mobile HUD parity now includes the upstream separate collapsible camera-stats notch with compact latitude, longitude, altitude, heading, and FPS rows while desktop retains the full camera statistics panel.

- Physical 3D borders and labels now follow the upstream low-level `useBorders` architecture: `/borders.geojson` is parsed into batched asynchronous wall primitives plus one label collection, exposed as the built-in Borders & Labels layer.

- Camera frustum rendering now follows the upstream `frustumGeometry`/`FrustumRenderer` math: camera entities with heading/azimuth metadata produce four glowing apex-to-corner polylines with default FOV, pitch, altitude, and range fallbacks plus stale-line cleanup.

- Satellite selection now follows upstream `useSatelliteFrustum`: selected satellite or surveillance-satellite entities render a moving nadir-oriented sensor-footprint cone with altitude-derived radius and plugin-specific cyan/red coloring.

## Known parity gaps

- Dynamic ES-module bundle plugin execution is not yet embedded in Rust; the runtime currently exposes Rust-native lifecycle contracts.
- Complete HUD/UI, upstream React/Cesium interaction details, and plugin-specific frontend modules are not yet translated. The initial WASM shell preserves only the existing scaffold UX. Core upstream Zustand slice semantics for globe, layers, timeline, UI selection/panels, filters, data, config, favorites, alerts, themes, and seeder health now have a direct Rust `AppStore` translation used by the WASM shell for entity state. Theme selection persists through `wwv-theme`, applies document-level theme tokens, and supports the upstream dark/black/light/legacy/tactical variants. Billboard icons now use the upstream high-DPI upscaling pipeline: one device-pixel-aware canvas render per URL, four concurrent image loads, cache reuse, in-flight deduplication, terrain-contrast backdrops, and asynchronous primitive replacement. Entity synchronization now uses the upstream chunked rendering contract for datasets over five hundred rows: five-hundred-row chunks are spread across animation frames, stale runs are cancelled atomically, removals flush only after completion, and small updates remain synchronous. Model-type entities now preserve manifest/plugin `modelUrl` options and use the upstream LOD promotion pipeline: nearby entities become heading-aware glTF primitives capped at thirty concurrent models while distant or failed loads remain in the billboard/point fallback. Global plugin/runtime errors now surface through the upstream-style dismissible bottom-center error toast with six-second auto-dismiss. Historical entity trails now follow the upstream primitive-pipeline behavior: plugin `trailOptions` are rendered as polylines from `properties.history`, continuously snap their tips to extrapolated positions, cull distant geometry, use dash/glow/color materials, and thicken or bypass distance culling while hovered/selected. The boot sequence now includes the upstream orbital loading overlay, deep-space camera reset/fly-in, staggered HUD entrance, camera-change/FPS synchronization, and a collapsible camera statistics HUD. The header search now implements upstream-style 300ms-debounced entity/property matching, exact/prefix/substring scoring, per-plugin top-five sections, recent-search history in `wwv_search_history`, keyboard navigation, outside-click dismissal, place autocomplete/details hooks, viewport-aware camera zoom selection, and entity/place selection behavior. Layer visibility controls now follow the upstream shared activation semantics: disabling clears entities/counts and dependent selection state. Deterministic per-layer entity budgets are translated with stable FNV-1a thinning, total-versus-rendered counts, and budget metadata. The animation-loop playback clock now has a direct Rust translation covering scrub resynchronization, playback speed, end clamping, 15fps store throttling, and live-clock reanchoring. Engine-websocket protocol helpers now cover plugin-id normalization, exponential backoff with jitter constants, auth/cleanup timing constants, defensive snapshot-freshness extraction, BFCache/visibility restoration with reset backoff, stable-connection timer cleanup, and server-computed seeder-health status deltas. Seeder health is emitted by the ingest scheduler, snapshotted by `/api/health`, relayed over websocket status frames, and rendered as live/stale/error layer badges using upstream error-over-stale-over-live priority. Timeline synchronization threshold/availability decisions are translated. The bottom timeline shell now supports playback mode, play/pause state, speed selection, upstream time-window selection, scrubbing, live-clock ticking, end-of-range clamping, and immediate enabled-plugin refetching when the window changes. The primitive pipeline now performs upstream-style mathematical horizon culling with dynamic/static processing cadence, 30-second capped velocity extrapolation for moving entities, zoom-derived stack clustering, ring/spiral spiderfier expansion and collapse animation, cluster-count hub badges, and plugin/entity clustering opt-outs. Globe commands now use upstream `type` wire shapes, are server-validated, broadcast over the live stream, and execute camera/layer/timeline/entity-focus behavior in Rust/WASM. Header region presets use the upstream Global/Americas/Europe/MENA/Asia/Africa/Oceania/Arctic coordinates, altitude, pitch, and three-second camera flight timing; boot starts at the upstream global preset. Entity focus now uses the upstream cameraGoTo vector/pitch-clamp math, transform-aware destination conversion, quintic flight timing, and animated temporary search-pin completion marker. Browser sessions now maintain upstream tab-scoped UUIDs, report camera state back into Rust, and POST upstream-shaped globe snapshots with a 10-second heartbeat to the authenticated state endpoint. The Rust/WASM shell now includes upstream-compatible email sign-in/sign-up flows so browser sessions can authenticate before state sync and globe-command polling. Globe commands are now queued per authenticated user and tab session, drained through the upstream polling contract, and resolved to the most recently active browser session. The JSON-RPC MCP server now exposes active-session discovery and upstream-style `pan_globe`, `focus_entity`, `toggle_layer`, and `set_timeline` command queueing with Bearer API-key authentication. Primitive rendering now uses upstream-style point/billboard/label collections behind the narrow Cesium bridge, including automatic SVG dot billboards, depth-test policy, distance display conditions, batch reconciliation, declarative manifest render options, Cesium picking, Rust-owned entity selection details, and hover/selection highlighting. Labels follow upstream behavior by appearing only for hovered or selected entities. Globe-command validation now mirrors the upstream SEC-04 command union, identifier bounds, coordinate ranges, timeline values, bbox shape, and typed filter values. The upstream client filter engine now has a direct Rust translation including JavaScript coercion, empty-filter, missing-definition, and AND semantics.
- Dynamic ES-module bundle loading foundation is implemented with Rust/WASM marketplace synchronization, plugin lifecycle polling, plugin-provided entity rendering, filter-definition capture, and browser-hosted MCP tool execution. MCP per-session catalog publication, browser invocation polling, result posting, server-side relay waiting, and core data-query tools (`search_entities`, `get_entities_in_region`, `get_entity_details`, `get_plugin_data`) are now translated in Rust/WASM. `setFilter`/`clearFilter` globe commands update the Rust filter store and rendering path uses upstream filter matching once plugin-provided definitions exist. MCP `set_filter`, `clear_filter`, and `get_plugin_filters` are implemented and were end-to-end validated against a browser-loaded dynamic bundle fixture. Redis-backed command queues, dynamic bundle plugin discovery/execution, geocoding/proximity/regional analytics tools, prompts, and Streamable HTTP transport details remain incomplete.
- Better Auth sign-out is now translated: `/api/ba/sign-out` deletes the current server session, clears the upstream cookie, returns success, and the WASM header exposes a dedicated signed-in Sign Out control.
- Floating camera streams now implement the core upstream CameraStream lifecycle: click-to-play overlay, loading state, media load/error capture, reset/stop controls, external-open control, HLS/iframe/image branching, proxied embeds, and image/MJPEG panning.
- The upstream Discord community link is now translated at the bottom of the data-layers tab with the Discord SVG treatment.
- The upstream legal footer is now translated with privacy-policy and cloud terms links fixed at the bottom of the shell.
- Left and right side panels now implement the upstream resizable-panel contract: edge drag handles, 260–800 px clamping, cursor/body resize state, CSS width variables, mobile-hidden handles, and toggle buttons that track panel width.
- Layer list items now follow the upstream LayerPanel/LayerItem contract much more closely: categorized grouping, search across names/ids, plugin icons, descriptions, trust/local badges, entity counts, server-clock freshness badges, budget badges, loading spinners, empty-seeder checklists, selection highlighting, and config-panel focus behavior.
- Marketplace lifecycle reload notification now follows upstream behavior: initial disabled-builtins snapshot, focus-sync change detection, bottom-center reload toast, manual reload, and dismissal.
- Marketplace hot-loading now implements upstream unverified-plugin batch gating with browser-persisted approvals/denials, selected-install counts, batch dialog actions, focus-sync debounce, and retryable failed loads.
- Marketplace default-plugin seeding is now translated: signed-registry `autoSeed` selection, fresh-install/idempotency guards, curated `DEFAULT_PLUGINS`, npm CDN entry reconstruction, verified trust stamping, local development `plugins-local` manifest scanning, and non-blocking failure behavior.
- Marketplace JWT grant/callback/PKCE/credential encryption and signed verified-registry trust stamping are now translated, including Ed25519 verification, ordered payload canonicalization, structured/legacy registry entries, and five-minute fail-open caching. Sideload/update checks and complete CORS behavior remain incomplete.
- Cloud tenant provisioning, workspace/instance/tier synchronization, cross-service nonce validation, setup-token completion, JWT/JWKS ticket issuance, organization/admin Better Auth plugin surfaces, and rate limiting remain incomplete.
- Alert event read endpoints, auth revoke/keys verify/setup status, feedback, GlitchTip tunnel, agent publish/stream, camera extract/proxy/iframe/stream/test, and several system endpoints are absent or partial.
- The scaffold still uses invented `earthquakes`/`iss` channel identifiers for live local ingestion; upstream production data channels are primarily external data-engine plugins. The new external package runtime is an additive ingestion bridge for source repositories, not a completed upstream marketplace/data-engine parity implementation.
- PostgreSQL-backed integration tests, frontend parity tests, load tests, security tests, and end-to-end browser validation are not yet complete.

Do not make this repository public until these gaps are closed or explicitly accepted and the full parity validation passes.
