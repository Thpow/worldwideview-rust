# Source license review — 2026-12-14

Scope: the 200 highest-frequency `core` packages selected by `tools/generate_license_matrix.py` (poll interval, then package id). The rows share the license families below; each family was reviewed as a redistribution decision for Atlas/Bliss outlets. This is a conservative operating decision, not legal advice.

| License family in package metadata | Rows | Decision | Operating rationale |
|---|---:|---|---|
| `public Yahoo Finance chart API response` | 51 | n | Yahoo market content is not affirmatively open-licensed; use internally and distribute only derived/transformed signals after legal review. |
| `Kalshi public market-data API; market content rights remain with Kalshi` | 43 | n | Metadata expressly reserves market-content rights to Kalshi. |
| `public exchange/market data API response` | 29 | n | Exchange market data is proprietary unless a separate license is obtained. |
| `MISO public market data` | 10 | n | Public access is not treated as redistribution permission. |
| `ISO New England public market data` | 6 | n | Public access is not treated as redistribution permission. |
| `IESO public market data` | 4 | n | Public access is not treated as redistribution permission. |
| `AEMO public market data` | 2 | n | Public access is not treated as redistribution permission. |
| `Nasdaq Trader public RSS data; usage subject to Nasdaq terms` | 2 | n | Metadata points to Nasdaq terms rather than an open redistribution license. |
| `ERCOT public market data` / `ERCOT public dashboard data` | 6 | n | Public access is not treated as redistribution permission. |
| `Elexon public market data` | 1 | n | Public access is not treated as redistribution permission. |
| `CAISO public outlook data` / `CAISO public OASIS data` | 3 | n | Public access is not treated as redistribution permission. |
| `ISO New England public operations data` | 2 | n | Public access is not treated as redistribution permission. |
| `CC BY 4.0; UKMTO incident text under Open Government Licence v3.0` | 9 | y | Redistributable with CC BY source attribution and OGL attribution for UKMTO incident text. |
| `CC BY 4.0` | 1 | y | Redistributable with CC BY source attribution. |
| `Edge or Not CC BY 4.0 with attribution` | 1 | y | Redistributable with Edge or Not attribution. |
| `US government public data` | 8 | y | US federal works are generally public domain domestically; keep source attribution. |
| `NOAA public data` | 4 | y | NOAA federal public data; keep NOAA attribution. |
| `Strait of Hormuz Ship Monitor free public JSON API; no key required` | 10 | unknown | Free access is documented, but package metadata does not carry an affirmative redistribution license. |
| `public/open data` | 8 | unknown | Too vague to establish redistribution rights without the provider's actual license. |

`unknown` means do not redistribute raw data. Derived-output decisions still need source-specific review before launch.
