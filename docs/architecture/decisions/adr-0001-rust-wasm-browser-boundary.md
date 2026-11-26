# ADR-0001: Rust/WASM browser application boundary

## Context

The upstream browser application is TypeScript/React because CesiumJS and bundle plugins are JavaScript ES modules. The translation requirement is to preserve the same frontend behavior while maximizing Rust/WASM. A browser application still cannot construct or control Cesium primitives without calling the CesiumJS API.

## Decision

The browser application state, websocket reconciliation, layer accounting, rendering decisions, and DOM coordination are implemented in the Rust/WASM crate `wwv-web`. JavaScript is confined to a narrow `WwvCesiumBridge` that creates the Cesium viewer and applies entity primitive updates. The bridge does not own application state or stream semantics.

## Consequences

This keeps frontend behavior in Rust while retaining direct interoperability with CesiumJS. It makes the boundary explicit and testable, but it requires wasm-bindgen artifacts to be generated and kept synchronized with the Rust crate. Deep upstream React/Resium behavior and dynamic JavaScript plugin execution still require additional translation work.
