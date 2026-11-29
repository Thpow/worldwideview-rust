# Security Policy

## Supported Versions

This project is pre-1.0 and deployed per-edition (`local`, `demo`,
`cloud`). Only the latest `main` revision receives security fixes.

## Reporting a Vulnerability

**Do not open a public issue for security reports.**

- Open a private vulnerability report via GitHub → Security →
  *Report a vulnerability* on this repository, or
- Contact the maintainers through the channels listed in `README.md`.

Include: affected route/component, reproduction steps, impact, and
whether the issue exists in the upstream TypeScript product
([silvertakana/worldwideview](https://github.com/silvertakana/worldwideview))
— upstream-originated issues should be reported there too.

Expected response: acknowledgement within a few days; fixes land on
`main` and are covered by `docs/parity-plan.md` hardening items.

## Scope Notes

- `docs/threat-model.md` documents deployment trust boundaries, the
  secret inventory, and known gaps (R1–R6 in
  `docs/secret-redaction-audit.md`).
- `tools/security_smoke.py` is the unauthenticated-route smoke suite;
  `tools/redaction_lint.py` and `tools/escape_lint.py` are CI ratchets
  for error-echo and innerHTML-escaping regressions.
- Never commit secrets. `.env*` is gitignored; feed-manifest
  `${VAR}` interpolations must stay env-sourced.
