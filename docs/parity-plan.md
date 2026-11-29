# Rust Rewrite Parity Plan

This document is the completion gate for making `worldwideview-rust` public. It translates the upstream TypeScript/Next.js product surface into Rust-owned modules and prevents an incomplete rewrite from being represented as finished.

## Licensing and attribution gate

- [x] Preserve Elastic License 2.0 text.
- [x] Add prominent modification notice in `NOTICE`.
- [ ] Audit every copied asset, schema, icon, plugin manifest, and documentation excerpt for required upstream notices.
- [ ] Confirm no license-key functionality is removed or circumvented.
- [ ] Confirm the software is not offered to third parties as a hosted or managed service.

## Foundation

- [x] Rust workspace with independent core, SDK, ingestion, server, and CLI crates.
- [x] WGS84 entity model, validation, search, region filtering, and antimeridian-aware bounding boxes.
- [x] Plugin manifest model covering type, format, trust tier, capabilities, data source, rendering, MCP declarations, and local data declarations.
- [x] Broadcast data bus with snapshot/upsert/remove/error events.
- [x] Axum API foundation and WebSocket stream.
- [x] Static browser globe shell using CesiumJS as the rendering bridge.
- [ ] Rust/WASM UI application replacing the temporary browser shell logic.
- [ ] Cesium rendering bridge isolated behind a narrow typed ABI.

## Data and rendering parity

- [ ] Entity primitive renderer parity: points, billboards, labels, polylines, polygons, and models.
- [ ] Automatic horizon culling.
- [ ] Chunked primitive rendering for large layers.
- [ ] Entity clustering, stacking, and spiderification.
- [ ] Camera control, selection, detail panels, and shareable view state.
- [ ] Timeline scrubber and historical playback.
- [ ] Multi-theme HUD matching the upstream visual system.
- [ ] GeoJSON layer support.
- [ ] Weather tile/layer support.
- [ ] Camera/CCTV extraction, proxy, iframe, stream, test, and traffic routes.

## Built-in source parity

- [x] USGS earthquake polling source.
- [x] ISS position polling source.
- [ ] Aviation source normalization and history.
- [ ] Maritime source normalization and history.
- [ ] Incident/conflict source normalization.
- [ ] Weather source normalization.
- [ ] Satellite TLE ingestion and propagation.
- [ ] Places search/details integration.
- [ ] Configurable external plugin data-source polling.

## API parity

The upstream application exposes roughly these API families. Each requires contract tests before parity can be claimed:

- [ ] health/readiness/build/service metadata
- [x] entity search and region query foundation
- [x] globe state and command foundation
- [x] realtime stream foundation
- [ ] authentication, setup, session tickets, revocation, and API keys
- [ ] instance/workspace provisioning, status, tier, and internal tenant lookup
- [ ] marketplace connect, callback, install, load, status, enable/disable, uninstall, sideload, update checks, and development loading
- [ ] alert rules and alert events
- [ ] user favorites
- [ ] agent publish/stream and browser-relay command execution
- [ ] MCP catalog, invocations, results, and server protocol compatibility
- [ ] license key verification and tier synchronization/sweeps
- [ ] feedback and observability tunnel endpoints

## Persistence, identity, and cloud parity

- [ ] PostgreSQL persistence with migrations.
- [ ] Installed plugin, setting, user, workspace, credential, API key, alert, organization, invitation, JWKS, setup token, and cross-service nonce models.
- [ ] Authentication and session management.
- [ ] Workspace tenancy and row-level isolation.
- [ ] Encryption-at-rest design for credentials.
- [ ] Rate limiting and abuse controls.
- [ ] Backup/restore and operational runbooks.

## Plugin platform parity

- [x] SDK trait and capability vocabulary foundation.
- [x] Manifest validation foundation.
- [ ] Declarative plugin executor.
- [ ] Bundle/plugin loader.
- [ ] Sandboxed executable plugin host.
- [ ] Runtime capability enforcement.
- [ ] Activation events and contribution points.
- [ ] Extension plugins and extension packs.
- [ ] Marketplace registry synchronization with signed trust metadata.
- [ ] Plugin installation, uninstallation, update, rollback, and local sideloading.
- [ ] Plugin-authoring CLI workflows.

## Security and production readiness

- [x] Threat model and trust-boundary documentation (see `docs/threat-model.md`).
- [x] Secret redaction in logs and error paths (audit in `docs/secret-redaction-audit.md`; R1–R3 + R8/R9 fixed via redaction PRs).
- [x] Dependency scanning and SBOM generation (cargo-deny + CycloneDX CI job; dependabot config PR).
- [x] CSRF/CORS policy appropriate to deployment mode (global session CSRF guard + WS origin check + ba origin guard; marketplace CORS).
- [x] Request size limits and per-route timeouts (request-guards PR; streaming paths exempted).
- [x] WebSocket authentication and tenant isolation (auth_gate + ticket auth + WS Origin check PR).
- [x] Integration tests for every public route (public-route-tests PR; crates/wwv-server/tests/api.rs).
- [x] End-to-end browser test for globe render, stream reconnect, search, region query, camera command, and plugin lifecycle (`tools/browser_smoke.py`).
- [x] Load test with at least 100k entities and multiple concurrent WebSocket clients (load-harness PR; 100k synthetic + 25 WS clients).
- [x] Docker production image and documented self-hosting path (`Dockerfile` + compose stack + `docs/self-hosting.md`).

## SAS-inspired derivative gate

Only after all applicable parity gates above are complete, create a separate private repository for the enterprise reinterpretation. It must not use SAS Institute trademarks, logos, trade dress, or copyrighted material. Its differentiating direction is:

- governed analytic workspaces and role-based operational workflows
- data lineage, audit trails, model/version governance, and reproducible intelligence products
- enterprise authentication, policy enforcement, and administrative controls
- composable analytic jobs and scheduled intelligence reports
- quality gates, approval states, and export controls for sensitive geospatial analysis
