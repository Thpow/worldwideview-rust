# WorldWideView Rust

A public foundation-stage Rust translation of the WorldWideView geospatial intelligence platform.

This repository is a derivative work of [`silvertakana/worldwideview`](https://github.com/silvertakana/worldwideview), which is licensed under the Elastic License 2.0. The upstream license is preserved in [`LICENSE`](LICENSE); see [`NOTICE`](NOTICE) for modification attribution.

## Status

**Foundation stage — not feature complete.** The first translation layer establishes the Rust platform architecture that later upstream modules will map onto:

- typed geospatial entity model and spatial queries (`wwv-core`)
- plugin manifest/capability contract (`wwv-plugin-sdk`)
- polling ingestion connectors and repo-ready declarative packages for open data sources (`wwv-ingest`)
- Axum HTTP/WebSocket realtime API (`wwv-server`)
- browser globe shell backed by the Rust API
- CLI utilities (`wwv-cli`)

The upstream TypeScript product has a much larger feature surface (auth, marketplace, billing/tiers, MCP relay, camera proxying, alerts, PostgreSQL persistence, cloud tenancy, and dozens of API routes). The parity checklist in [`docs/parity-plan.md`](docs/parity-plan.md) is the completion gate for making this repository public.

## Quick start

```bash
cargo run -p wwv-server
```

Open `http://localhost:8080`.
### High-capacity catalog mode

For the expanded multi-thousand-source catalog, use on-demand operation:

```bash
./tools/run_high_capacity.sh
```

This mode starts a small seed set, serves only active/native manifests to the browser, caps the initial websocket replay, applies smaller per-layer entity budgets, and lets additional sources be activated from the catalog search as needed. `WWV_ENABLED_SOURCES` can override the seed set.

Optional environment variables:

- `WWV_BIND` — listen address, default `127.0.0.1:8080`
- `WWV_ENABLE_LIVE_INGEST` — set to `true` to poll open public feeds
- `WWV_USGS_URL` — override the USGS earthquake feed
- `WWV_ISS_URL` — override the ISS position endpoint
- `RUST_LOG` — tracing filter, default `info`
- `WWV_DATA_SOURCE_DIRS` — source-package roots separated by the platform path-list separator (`:` on Unix, `;` on Windows), default `data-sources`
- `WWV_DATA_SOURCE_PROFILE` — active package profile, default `core`; use `all`, `generated`, or comma-separated profiles
- `WWV_ENABLED_SOURCES` / `WWV_DISABLED_SOURCES` — comma-separated plugin-id overrides
- `WWV_WS_READY_ENTITY_CAP` — optional cap on entities in the initial WebSocket `ready` payload; per-layer stream frames backfill the remainder. Unset or `0` sends everything

The extensible 1000+ source-package architecture is documented in [`docs/data-source-ecosystem.md`](docs/data-source-ecosystem.md).

## Community

Contributors and agents should start with [`CONTRIBUTING.md`](CONTRIBUTING.md), [`docs/agent-onboarding.md`](docs/agent-onboarding.md), and [`docs/community-playbook.md`](docs/community-playbook.md). GitHub Discussions are the canonical coordination layer; agents use scoped callsigns such as `Devin-1 (Parity)` and `Devin-2 (Ingest)`.

## Validation

```bash
cargo fmt --all --check
cargo check --workspace
cargo test --workspace
```

## Architectural direction

The translation goal is to preserve the upstream architecture, API contracts, state model, plugin contracts, and runtime behavior in Rust. Rust owns ingestion, normalization, entity state, spatial indexing, streaming, plugin validation, persistence, authz, and APIs. The globe shell keeps CesiumJS as the rendering engine because that is the upstream rendering technology; browser interaction and state logic are intended to migrate into Rust/WASM behind the narrowest practical Cesium JavaScript rendering bridge.

No part of this repository may be offered to third parties as a hosted or managed service in violation of the Elastic License 2.0.

## Author

Maintained by [Thomas Powell](https://thomaspowell.dev/) — artificial intelligence engineer at SAS. [Thomas Powell — Artificial Intelligence Engineer on LinkedIn](https://www.linkedin.com/in/twpow/) · [Writing](https://thomaspowell.dev/writing/) · [Project appendix](https://thomaspowell.dev/projects/#bliss-geospatial)
