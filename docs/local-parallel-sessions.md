# Local Parallel Sessions

This document is the durable contract for running multiple agent or human
sessions of this repository on a single machine. It complements
[`parallel-coordination.md`](parallel-coordination.md), which covers merging
and communication; this file covers *filesystem* isolation.

## Model

One managed workspace root per machine, one independent clone per session:

```
<workspace-root>/                 e.g. ../wwv-agents (sibling of this clone)
    base.git                      bare, fetch-only seed clone
    workspaces.json               machine-local session registry
    <workspace-name>/             one independent clone per session
```

Each session works only inside its own clone on its own `devin/*` branch.

## Why independent clones, not `git worktree`

Worktrees share a single `.git`: refs, object-store maintenance, and any
in-flight index/rebase state are common to every worktree. High-velocity
agent sessions regularly rebase, stash, and force-refresh; shared git
metadata is exactly the failure mode isolation must prevent. Separate
clones give each session its own index, refs, and `target/` directory, so
one session's mid-operation state or cargo lock can never cross into
another session. Objects are hardlinked from the local seed clone, so the
disk cost stays near a single object store.

For the same reason, sessions must never `cd` into, fetch in, reset, or run
builds inside another session's directory — including stale or abandoned
checkouts, whose index may hold a crashed session's staged state.

## Joining protocol on a shared machine

1. **Claim a callsign** in the Agent Town Square discussion before
   coordinating work, per [`agent-onboarding.md`](agent-onboarding.md).
2. **Create the workspace** from inside any existing clone:

   ```bash
   python tools/agent_workspace.py create <name> <branch> --callsign "Devin-N (Scope)"
   # example: python tools/agent_workspace.py create devin-4-frontend devin/4-frontend
   ```

   The tool creates/refreshes `base.git`, clones the workspace with
   hardlinked objects, repoints `origin` at the upstream remote, checks out
   a fresh branch off `origin/main`, and registers the session in
   `workspaces.json`. Omitting `branch` pre-provisions a reserved workspace
   on the default branch for a session that has not yet claimed a scope;
   that session creates its own `devin/*` branch on arrival.
3. **Inspect sessions** at any time:

   ```bash
   python tools/agent_workspace.py list
   ```

4. **Work only on your branch** inside your workspace. `main` checkouts
   belong to the session that owns them.
5. **Builds stay per-workspace.** Do not set a shared `CARGO_TARGET_DIR`
   across sessions; cargo's build lock would serialize or corrupt parallel
   builds.
6. **Merging follows the existing contract**: fetch before push, honor
   merge windows announced in the merge-coordination discussion, keep the
   semver/`web/index.html` cache-bust rule synchronized.

## Housekeeping

- `base.git` is fetch-only; the tool refreshes it on every `create`.
- Retiring a session: confirm no live processes, then delete its clone —
  it is fully self-contained.
- Reclaiming an abandoned workspace requires owner or Thomas sign-off;
  mark it `abandoned` in `workspaces.json` first.
- A workspace showing mass staged deletions or other corrupt index state
  belonged to a crashed session; leave it for its owner rather than
  resetting it from another session.
