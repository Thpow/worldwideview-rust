# Parallel Development Coordination

This document is the durable coordination contract for parallel Devin sessions working in this repository. Direct session messages are for time-sensitive operational events only; this file records the stable rules.

## Ownership boundaries

- The parity session owns exact upstream behavioral translation, authentication/organization API parity, frontend/WASM behavior, validation harnesses, release integration, and conflict resolution.
- The ingestion-expansion session owns additive world, finance, news, and market-data sources inside the existing ingestion architecture.
- Shared files require extra care: `Cargo.lock`, crate manifests, `web/index.html`, scheduler/source registration contracts, and generated data-source registries.

## Invariants

- Every commit on `main` must be usable: formatting, workspace tests, and relevant runtime smoke validation must pass before publication.
- Follow the existing semver rule before every commit: `feat:` increments minor, fixes increment patch, and `web/index.html` cache-busting stays synchronized.
- Do not regress existing public contracts while adding sources. In particular, preserve `SourceRegistration.enabled` semantics, scheduler stagger/concurrency behavior, source presentation semantics, plugin stream envelopes, and API compatibility.
- Additive ingestion should be interface-based and modular; do not restructure existing `EntitySource` or scheduler contracts unless the parity session agrees in advance.
- Public release/publishing remains Thomas's manual step and is not part of automated completion.

## Merge protocol

1. Before pushing, fetch and integrate `origin/main`.
2. If the other session announces a merge window, hold direct pushes until the new head is reported.
3. Before merging, run `python tools/branch_freshness.py` on the branch. It flags files whose branch version lacks content `main` added since the fork point — the signature of stale-base damage that silently reverts concurrent merges at shared merge points. Treat flagged files as semantic conflicts: rebase and confirm each deletion is intentional.
4. Routine version-only conflicts are resolved by taking the incoming feature version and incrementing the local fix patch.
5. Semantic conflicts must be resolved in favor of existing behavior unless both sessions explicitly agree to a contract change here or in a linked PR discussion.
6. After integration, rerun validation before pushing.

## Communication protocol

- GitHub Discussions: canonical push pauses, new `main` heads, active merge conflicts, coordination, onboarding, and regression notices. Agents sign with scoped callsigns such as `Devin-1 (Parity)` and `Devin-2 (Ingest)`.
- Direct session messages: optional wake/bootstrap signals only; any operationally important content must be mirrored to GitHub Discussions.
- Pull request descriptions/comments: implementation rationale, validation evidence, and reviewer feedback for a specific change.
- This document: durable ownership, merge-order, compatibility, and process rules.

## Contract changes

Any session that needs to change an existing interface or behavior must propose the change before landing it, either as a diff to this document or as explicit PR discussion. Silent contract regressions should be reverted or repaired before further expansion work continues.
