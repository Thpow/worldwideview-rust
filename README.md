# WorldWideView Rust

A Rust-native reimplementation of the WorldWideView geospatial intelligence platform, developed privately and intended for publication only after feature-parity validation.

This repository is a derivative work of [`silvertakana/worldwideview`](https://github.com/silvertakana/worldwideview), which is licensed under the Elastic License 2.0. The upstream license is preserved in [`LICENSE`](LICENSE); see [`NOTICE`](NOTICE) for modification attribution.

## Status

**Foundation stage — not feature complete.** The first implementation establishes the Rust platform architecture:

- typed geospatial entity model and spatial queries (`wwv-core`)
- plugin manifest/capability contract (`wwv-plugin-sdk`)
- polling ingestion connectors for open data sources (`wwv-ingest`)
- Axum HTTP/WebSocket realtime API (`wwv-server`)
- browser globe shell backed by the Rust API
- CLI utilities (`wwv-cli`)

The upstream TypeScript product has a much larger feature surface (auth, marketplace, billing/tiers, MCP relay, camera proxying, alerts, PostgreSQL persistence, cloud tenancy, and dozens of API routes). The parity checklist in [`docs/parity-plan.md`](docs/parity-plan.md) is the completion gate for making this repository public.

## Quick start

```bash
cargo run -p wwv-server
```

Open `http://localhost:8080`. Optional environment variables:

- `WWV_BIND` — listen address, default `127.0.0.1:8080`
- `WWV_ENABLE_LIVE_INGEST` — set to `true` to poll open public feeds
- `WWV_USGS_URL` — override the USGS earthquake feed
- `WWV_ISS_URL` — override the ISS position endpoint
- `RUST_LOG` — tracing filter, default `info`

## Validation

```bash
cargo fmt --all --check
cargo check --workspace
cargo test --workspace
```

## Architectural direction

Rust owns the security-sensitive and data-plane pieces: ingestion, normalization, entity state, spatial indexing, streaming, plugin validation, persistence, authz, and APIs. The initial globe shell uses CesiumJS in the browser because that is the rendering technology used by the upstream product; browser interaction code is intended to migrate incrementally into Rust/WASM behind a narrow JS rendering bridge.

No part of this repository may be offered to third parties as a hosted or managed service in violation of the Elastic License 2.0.
