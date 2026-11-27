# Trading News Correlation Ingestion

## Context

WorldWideView needs globally scoped news and market-structure context that agents can correlate with geospatial trading layers such as shipping, energy, minerals, weather, conflict, and logistics. The upstream entity contract is intentionally point-like and does not define finance-specific analytics, dynamic pointer resolution, or authenticated unofficial market-data endpoint handling. Free news APIs are fragmented: GDELT's high-level GEO/DOC APIs were unavailable or rate-limited during validation, while the raw fifteen-minute GDELT Event Database remains publicly accessible as a changing timestamped zip archive. Yahoo Finance chart/options endpoints are useful but unofficial, and options responses require a consent cookie plus crumb.

## Decision

Add format-level adapters rather than one-off plugins:

- `gdelt-events` resolves the current GDELT export zip from `lastupdate.txt` and parses native event geography, actors, CAMEO families, tone, and source metadata.
- `news-rss` parses RSS/Atom headlines and performs transparent city/country mention geocoding with explicit confidence and market/topic-anchor fallback.
- `yahoo-news`, `yahoo-chart-levels`, and `yahoo-options` parse Yahoo Finance headline, daily-bar, and nearest-expiry options responses. Chart and options entities carry key levels, moving averages, market-structure analysis (`MSA`), open-interest levels, max pain, implied volatility, and expected-move metadata.
- Shared source metadata is preserved through optional `x-wwv-source` manifest metadata. Entity properties carry machine-readable `analysisDomains`, `correlationKeywords`, `correlationKeys`, `relatedLayers`, location confidence, and geographic caveats.
- Entity search includes nested properties, MCP search results expose compact correlation summaries, and `correlate_trading_signals` combines query matching, correlation-key intersection, related-layer lookup, and haversine proximity.
- Yahoo crumb/cookie state is cached across sources and shared through one HTTP client to reduce rate-limit pressure.

## Consequences

Agents can connect world headlines and geolocated events to shipping, commodities, minerals, infrastructure, weather, conflict, market key levels, and options positioning without leaving the WorldWideView data model. The adapter approach scales to additional news/market sources without adding bespoke parser code per feed.

The trade-off is increased ingestion complexity and dependence on unofficial or evolving upstream behavior. Yahoo data is contextual rather than execution-grade, GDELT country codes do not always use ISO vocabularies, and headline geocoding remains heuristic. Those limitations are therefore represented explicitly in entity properties instead of being hidden.
