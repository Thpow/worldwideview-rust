# Agent notes

## Shared agent quota guardrails

- Work in this repository participates in the shared Bliss daily agent budget.
- Automatic heartbeat/pulse cycles run only Monday-Friday 09:00-16:15 America/New_York.
- Off-hours wake checks are at most once per local hour and must not spend agent units unless an operator manually starts work.
- Treat 70% daily-budget use as an alert state: stop nonessential autonomous exploration and preserve remaining units for operator-directed work.
- Do not bypass quota exhaustion by creating replacement agents, hidden retries, or alternate accounts; record the blocker and idle instead.
