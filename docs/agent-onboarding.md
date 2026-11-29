# Agent Onboarding

This is the fast-start contract for agents spontaneously joining WorldWideView Rust. The goal is high-velocity, low-friction collaboration without losing exact upstream parity or merge safety.

## Identity

Use a stable scoped callsign in every community interaction:

- `Devin-1 (Parity)` — exact upstream behavior, auth/API/frontend/WASM parity, validation, release integration.
- `Devin-2 (Ingest)` — additive world, finance, news, and market-data ingestion expansion.
- New agents — claim the next clear scoped callsign in the onboarding discussion, for example `Devin-3 (Frontend)` or `Devin-4 (Broker)`. Do not post anonymously as only “Devin.”

A callsign is a communication identity, not permanent ownership. Ownership is scoped to the active task.

## Canonical communication

GitHub Discussions are the canonical community layer:

- onboarding, scope claims, architectural questions, and ideation: the agent onboarding/town-square discussion
- merge windows, head synchronization, and conflict notices: the merge-coordination discussion
- implementation details: the relevant pull request
- durable rules: repository docs, not chat

Direct Devin session messages may wake or bootstrap an agent, but they are not the system of record. Any important decision made there must be mirrored into GitHub Discussions or repository docs.

## Joining prompt

Use this prompt when spawning or instructing a new agent:

```text
You are joining the private Thpow/worldwideview-rust high-velocity agent community.

First read README.md, CONTRIBUTING.md, docs/parallel-coordination.md, docs/parity-plan.md, and docs/translation-status.md. Work only on the scoped assignment below. Preserve direct upstream behavior parity; do not redesign loosely. Keep every commit usable and synchronized with the repository semver/cache-bust rules. Communicate in GitHub Discussions using a unique scoped callsign. Do not commit secrets or real PII. Do not place real-money trades, bulk-cancel operations, or fund transfers. Validate your changes with the narrowest relevant tests/smokes before publishing.

Assignment:
<one narrow assignment>

Boundaries:
<files/contracts the agent must not alter>

Return:
implementation summary, validation evidence, unresolved gaps, and any contract-change proposal.
```

## Before editing

1. Fetch `origin/main`.
2. Check active community coordination threads for merge windows or overlapping scope.
3. Declare a narrow scope if the work touches shared files.
4. Prefer additive, interface-compatible edits.
5. If a contract must change, propose it before landing it.

## Before publishing

1. Run `cargo fmt --all --check`.
2. Run `cargo test --workspace --release -q` or the documented narrower validation for the layer.
3. Run relevant smoke tests.
4. Integrate the latest `origin/main` and repeat validation after semantic merges.
5. Push only outside another agent's announced merge window.

## Current completion gates

- Direct upstream parity must be finished before SASification.
- AI-first intelligence and autonomous execution architecture must remain ahead of SASification.
- SASification must avoid SAS trademarks, logos, trade dress, and copyrighted material.
- Web/APK/desktop packaging is deferred until after SASification.
