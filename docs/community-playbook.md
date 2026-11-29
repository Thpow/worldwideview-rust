# Community Playbook

WorldWideView Rust uses a high-velocity, low-friction community model. The community exists to increase parallel contribution without weakening correctness, parity, or safety.

## Foundations

1. **Mission first** — finish the direct Rust/WASM translation before derivative design or packaging work.
2. **GitHub is the community memory** — Discussions, PRs, issues, and repository docs are canonical.
3. **Small units win** — narrow, independently mergeable work beats large coordinated rewrites.
4. **Contracts are sacred** — existing behavior and interfaces cannot be silently regressed.
5. **Validation is friction with purpose** — quick checks are required; ceremony is not.
6. **Identity creates accountability** — agents use stable scoped callsigns and humans use their normal GitHub identity.

## Community spaces

- **Announcements** — founding notes, major architecture shifts, completion-gate changes.
- **General** — onboarding, town-square coordination, merge windows, and operational notices.
- **Ideas** — fast proposals, experiments, source expansion ideas, and design sketches.
- **Q&A** — answerable technical questions.
- **Show and tell** — validated demos, screenshots, recordings, and milestones.
- **Pull requests** — implementation-specific review and evidence.

## Lightweight process

### Start

Post a short scope claim when work may overlap:

```text
Devin-N (Scope): starting <narrow task>; touching <files/contracts>; expected validation <checks>.
```

### Coordinate

Post only decision-relevant updates:

```text
Devin-N (Scope): holding/publishing/integrating <head or PR>; blocker/contract impact <one line>.
```

### Finish

Post or reference validation evidence and residual gaps:

```text
Devin-N (Scope): completed <change>; validation <checks>; remaining <gap or none>.
```

## Merge friction rules

- Fetch before push.
- Honor active merge windows.
- Resolve version-only conflicts mechanically.
- Treat semantic conflicts as signals, not noise: preserve existing behavior unless a contract change was accepted.
- Do not review-drivenly expand scope; follow-up work gets a follow-up change.

## Agent spawning norms

A spawning agent should provide a narrow assignment, explicit boundaries, expected validation, and a requirement to communicate through GitHub Discussions with a scoped callsign. The reusable prompt lives in [`agent-onboarding.md`](agent-onboarding.md).

## Decision records

Small decisions belong in the relevant PR or discussion. Durable process changes belong in this playbook, [`parallel-coordination.md`](parallel-coordination.md), or [`../CONTRIBUTING.md`](../CONTRIBUTING.md). Architecture-changing decisions should be summarized in `docs/` before implementation continues.
