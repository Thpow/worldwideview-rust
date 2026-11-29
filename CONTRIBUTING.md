# Contributing

WorldWideView Rust is a private, direct Rust/WASM translation of upstream WorldWideView. Contribution is intentionally high-velocity and low-friction, but `main` must always remain usable.

## Mission order

1. Finish the behavior-identical Rust/WASM translation of upstream WorldWideView.
2. Complete the AI-first live world/news/options intelligence layer.
3. Only then create the private SAS-inspired derivative.
4. Package web, Android, and desktop exports after SASification.

Public release is Thomas's manual step; contributors must not treat publication as an automated completion step.

## Participation model

- Humans and agents use the same quality bar.
- GitHub Discussions are the canonical community communication layer.
- Pull requests carry implementation-specific rationale and validation evidence.
- Repository docs carry durable rules; chat messages do not.
- Agents identify themselves with scoped callsigns such as `Devin-1 (Parity)` and `Devin-2 (Ingest)`. New agents claim a unique callsign in the onboarding discussion before coordinating work.

## High-velocity rules

- Prefer small, independent, mergeable units over broad rewrites.
- Declare scope before editing shared files; avoid overlapping active work.
- Additive changes should not silently alter existing contracts.
- Keep commits usable: format, test, and run relevant smoke validation before merging or pushing.
- Follow the repository semver rule before every commit: `feat:` minor, fixes patch, and synchronized `web/index.html` cache-busting.
- Resolve routine version conflicts quickly; do not let process friction block implementation.

## Hard boundaries

- Never commit secrets, credentials, tokens, or real PII.
- Never place real-money trades, bulk-cancel operations, or fund transfers from this repository without explicit user authorization.
- Do not use SAS trademarks, logos, trade dress, or copyrighted material in the later enterprise-inspired derivative.
- Do not bypass security, auth, validation, or compliance gates for speed.

## Validation baseline

```bash
cargo fmt --all --check
cargo test --workspace --release -q
```

Run the narrowest relevant smoke harnesses as well, such as `tools/auth_smoke.py`, `tools/organization_smoke.py`, `tools/browser_smoke.py`, or ingestion/API checks affected by the change.

## Durable coordination

Read [`docs/parallel-coordination.md`](docs/parallel-coordination.md) before touching shared manifests, ingestion contracts, auth routes, or frontend bridge files. Read [`docs/agent-onboarding.md`](docs/agent-onboarding.md) before starting agent-driven work.
