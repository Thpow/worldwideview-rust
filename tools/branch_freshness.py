#!/usr/bin/env python3
"""Branch-freshness audit: flags files where a feature branch appears to
have clobbered main-side changes made since the branch's fork point.

Motivation: during the 2026-11 merge-train incident, several PRs were
authored on stale bases (or resolved rebase conflicts by keeping their
own old copy). Each such merge textually succeeded but silently reverted
concurrent work at shared merge points — for example the router
middleware tail in crates/wwv-server/src/routes.rs, where five merged
features were lost across five sequential merges. Hosted CI being red at
the time meant nobody noticed until the lib target stopped compiling.

This tool implements the detectable signature of that pattern: for every
file the branch touches, check whether the lines main added to that same
file since the fork point still exist in the branch's version. A branch
that legitimately builds on those additions (or never saw them because
it edits an unrelated region) is fine; a branch whose file version is
missing most of them is almost certainly stale.

Usage:
  python tools/branch_freshness.py [head_ref] [--base BASE] [--quiet]

  head_ref   ref to audit (default: HEAD)
  --base     ref to compare against (default: origin/main)

Exit code 1 when suspect files are found, so it can gate a merge window.
"""

import subprocess
import sys

IGNORE = {
    "Cargo.lock",          # every PR bumps the synced version
    "web/index.html",      # cache-bust params churn with every merge
}
MIN_LINE_LEN = 25          # ignore tiny context lines that collide often
REPORT_LIMIT = 20


def git(*args):
    return subprocess.run(
        ["git"] + list(args), capture_output=True, text=True
    ).stdout


def added_lines(old_ref, new_ref, path):
    diff = git("diff", f"{old_ref}..{new_ref}", "--", path)
    out = []
    for line in diff.splitlines():
        if line.startswith("+") and not line.startswith("++"):
            content = line[1:].strip()
            if len(content) >= MIN_LINE_LEN:
                out.append(content)
    return out


def suspect_files(base_ref, head_ref):
    merge_base = git("merge-base", base_ref, head_ref).strip()
    if not merge_base:
        raise SystemExit(f"no merge base between {base_ref} and {head_ref}")
    main_side = set(git("diff", "--name-only", merge_base, base_ref).split())
    head_side = set(git("diff", "--name-only", merge_base, head_ref).split())
    out = []
    for path in sorted((main_side & head_side) - IGNORE):
        additions = added_lines(merge_base, base_ref, path)
        if not additions:
            continue
        try:
            head_text = git("show", f"{head_ref}:{path}")
        except OSError:
            continue
        missing = [line for line in additions if line not in head_text]
        if missing:
            out.append((path, len(additions), len(missing)))
    return out


def main():
    args = sys.argv[1:]
    quiet = "--quiet" in args
    args = [a for a in args if a != "--quiet"]
    base_ref = "origin/main"
    if "--base" in args:
        i = args.index("--base")
        base_ref = args[i + 1]
        del args[i : i + 2]
    head_ref = args[0] if args else "HEAD"

    suspects = suspect_files(base_ref, head_ref)
    if not suspects:
        if not quiet:
            print(f"branch_freshness: {head_ref} is fresh vs {base_ref}")
        return 0
    print(f"branch_freshness: {len(suspects)} file(s) may clobber {base_ref}:")
    for path, total, missing in suspects[:REPORT_LIMIT]:
        print(f"  {path}: {missing}/{total} main-side additions absent")
    if len(suspects) > REPORT_LIMIT:
        print(f"  ... and {len(suspects) - REPORT_LIMIT} more")
    print(
        "\nThese files changed on both sides since the fork point, and the"
        f" {head_ref} version lacks content {base_ref} added since. Rebase"
        " and confirm each hunk intentionally removes that content before"
        " merging."
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
