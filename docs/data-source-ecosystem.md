# WorldWideView Rust Data-Source Ecosystem

This repository is private. The data-source ecosystem is designed for private operation first: every generated package defaults to private-repository handling, no credentials are committed, and publication requires an explicit owner decision.

## Goal and scaling model

The goal is **1000+ fully integrated Earth data-source plugins** covering as many free/open world datasets as can be implemented reliably. Hand-writing one parser per source does not scale, so the implementation uses layered integration strategies:

1. **Universal format adapters** in `wwv-ingest` for GeoJSON, JSON records, CSV, KML/KMZ, ArcGIS FeatureServer JSON, generic GeoRSS, GML/WFS XML, NOAA/NDBC XML, GDACS RSS XML, UNESCO XML, GDELT event archives, RSS news feeds, and Yahoo Finance market/news responses.
2. **Automatic coordinate detection** for common JSON/CSV schemas (`latitude`/`lat`/`y`, `longitude`/`lon`/`lng`/`x`, nested GeoJSON-style locations), so long-tail open-data endpoints need only a declarative package.
3. **Explicit field mappings** for high-value nonstandard feeds such as OpenSky state vectors and Launch Library pad coordinates.
4. **Repo-ready packages** in `data-sources/`: every source has its own directory containing `plugin.json` and `README.md`, and each directory can become an independent private repository.
5. **Generated long-tail packages** from public ArcGIS FeatureServer catalogs, OpenDataSoft portals, CKAN-catalogued ArcGIS services, and CKAN open resources (direct files, DataStore APIs, KML/KMZ placemarks, and GeoJSON-capable WFS services). These common protocols span thousands of public agencies, so a small set of robust adapters can integrate many independently operated world datasets.

This is not a static list bolted onto the server. It is an extensible package system: source repositories can be added, removed, refreshed, or selectively activated without changing Rust code unless a genuinely new wire format appears.

## Runtime integration

`wwv-server` scans directories listed in `WWV_DATA_SOURCE_DIRS` (default: `data-sources`). Any nested directory containing `plugin.json` or `wwv-plugin.json` is validated and instantiated as an `EntitySource`. When live ingestion is enabled, each source polls upstream data, normalizes results into the upstream flat `GeoEntity` contract, replaces its layer in the entity store, publishes a snapshot to the realtime bus, and appears in `/api/plugins/manifests` plus the globe layer state.

Supported `dataSource.format` values:

| Format | Use |
|---|---|
| `geojson` | Standard GeoJSON FeatureCollections, including points and representative points extracted from lines/polygons; used for Digitraffic vessel/train positions |
| `json` | Automatic JSON record detection with common coordinate names and nested location/geometry objects |
| `json-mapped` | Explicit upstream-style `fieldMapping` paths for irregular APIs |
| `csv` | CSV/TSV/semicolon-delimited tabular data with automatic coordinate-header detection or explicit field mappings, including supported CSV/JSON members inside zip archives |
| `arcgis-json` | ArcGIS FeatureServer/MapServer layer query JSON |
| `gdacs-rss` | GDACS disaster alert RSS with namespaced geolocation |
| `georss` | Generic RSS/Atom GeoRSS point items |
| `gml` | GML/WFS feature members, including mineral and government geospatial services without GeoJSON output |
| `kml` / `kmz` | KML placemarks, including the first KML document inside bounded KMZ archives |
| `ndbc-xml` | NOAA NDBC active station XML |
| `unesco-xml` | UNESCO World Heritage XML rows |
| `gdelt-events` | Fifteen-minute GDELT Event Database pointer/index plus zipped tab-separated event archive, using action/actor coordinates and CAMEO event metadata |
| `news-rss` | RSS/Atom world-news feeds with transparent city/country mention geocoding and market/topic-anchor fallback |
| `yahoo-news` | Yahoo Finance market headlines anchored explicitly to relevant market/topic hubs without implying article event geography |
| `yahoo-chart-levels` | Daily futures/index/FX/crypto bars converted into key levels, moving averages, market-structure analysis (MSA), ATR, volatility, support/resistance, and pivot metadata |
| `yahoo-options` | Yahoo Finance nearest-expiry options chains using cached consent-cookie/crumb authentication, converted into open-interest support/resistance, max pain, put/call ratios, implied volatility, and expected-move key levels |
| `cftc-cot-socrata` | CFTC Public Reporting commitments-of-traders JSON converted into weekly futures positioning, speculative/commercial net positions, positioning bias, and market correlation keys |
| `deribit-options` | Live Deribit currency option books aggregated into nearest-expiry open-interest positioning, max pain, implied volatility, and strike barriers |
| `coinbase-orderbook` / `kraken-orderbook` | Live public exchange order books converted into spread, one-percent depth, liquidity imbalance, and visible bid/ask walls |
| `ecb-fx` | Official ECB euro foreign-exchange reference-rate XML for major currencies |
| `treasury-yield-curve` | Official US Treasury daily yield-curve CSV converted into benchmark yields, curve spreads, shape classification, and macro key levels; `{year}` URL templates resolve to the current US calendar year at each poll |
| `eia-wpsr-table` | Official EIA Weekly Petroleum Status Report CSV tables converted into inventory/refinery/production/trade observations with PADD/country geography, week/year changes, key levels, units, and energy-market MSA |
| `eia-natural-gas-storage` | Official EIA Weekly Natural Gas Storage Report JSON converted into regional inventory observations with prior-week/year/five-year-average levels, net injections/withdrawals, implied flows, storage surpluses, key levels, and energy-market MSA |
| `cboe-daily-options-statistics` | Official Cboe daily options market-statistics pages decoded from React Flight data into product volume/open interest, put/call positioning ratios, key thresholds, and options-market MSA |
| `crypto-sentiment-positioning` | Merged CoinGecko global market and Alternative.me fear/greed JSON converted into crypto market liquidity, breadth, asset dominance, sentiment, key levels, and MSA |
| `coingecko-derivatives-positioning` | CoinGecko cross-exchange perpetual-contract JSON converted into high-turnover crypto derivatives positioning, turnover/open-interest estimates, basis, spread, venue funding context, key levels, and MSA |
| `finra-short-volume` | Official FINRA consolidated daily short-sale volume files converted into aggregate market flow and high-volume symbol positioning with short ratios, exempt volume, key thresholds, ticker correlations, and equity-flow MSA |
| `caiso-lmp` | Official CAISO OASIS zipped five-minute real-time locational marginal price CSV converted into NP15/SP15/ZP26 hub prices, energy/congestion/loss components, UTC-day key levels, and power-market MSA |
| `nyiso-lbmp` | Official NYISO integrated hourly real-time zonal LBMP CSV converted into zone/interface prices, marginal loss/congestion components, cross-zone spreads, operating-day key levels, and power-market MSA |
| `elexon-market-index` | Official Elexon Market Index Data JSON converted into APX/N2EX wholesale power prices, volumes, volume-weighted averages, UTC-day key levels, and UK power-market MSA |
| `elexon-system-prices` | Official Elexon settlement System Sell/Buy Price JSON converted into balancing-market cash-out prices, imbalance direction/volume, accepted balancing actions, settlement-day key levels, and UK power-market MSA |
| `elexon-generation-mix` | Official Elexon five-minute generation-outturn JSON converted into fuel-level output, net-generation shares, import/export and pumping states, UTC-day key levels, and UK power-market MSA |
| `ieso-zonal-prices` | Official IESO real-time virtual zonal power XML converted into Ontario zone prices, loss/congestion components, same-interval cross-zone spreads, current-hour key levels, and Canadian power-market MSA |

Invalid or unlocated rows are skipped rather than allowing one malformed record to disable an entire long-tail source. Required-key packages are skipped cleanly until their declared environment variables are present.


## Trading news, key levels, and correlation

The curated core catalog now includes six complementary trading-intelligence families:

1. **Geolocated world events**: `earth.gdelt-global-news-events` polls the fifteen-minute GDELT Event Database index, resolves the current export archive, and normalizes global news events with actors, action/actor coordinates, CAMEO event/root codes, Goldstein scale, tone, mention/article counts, source URLs, conflict/cooperation classification, and trading-relevance metadata.
2. **Headline access**: Google News RSS packages cover world markets, energy, shipping/supply chains, geopolitical risk, central banks/rates, metals/mining, agriculture/food, semiconductors, aviation, cyber/infrastructure, climate/commodity risk, Africa, the Middle East, Europe, Asia-Pacific, Latin America, Russia-Ukraine, and Arctic shipping/energy. Yahoo Finance packages add symbol/topic-oriented market headlines. Headline items are geocoded only when city/country mentions are explicit; otherwise the manifest anchor is used and `isEventLocation=false` prevents agents from confusing a market hub with the event location.
3. **Futures positioning**: CFTC Public Reporting packages convert weekly commitments-of-traders rows for grains, metals, equity indexes, FX, and Bitcoin into open-interest and managed-money/leveraged-fund/commercial positioning anchored to the relevant exchange. These packages provide positioning context for key levels, options, commodity news, and macro headlines.
4. **Market microstructure and official rates**: Deribit packages aggregate live BTC/ETH options positioning; Coinbase and Kraken packages expose live order-book spread, depth imbalance, and visible liquidity walls; CoinGecko aggregates high-turnover cross-exchange perpetual positioning and global crypto liquidity/dominance; Alternative.me adds Bitcoin-specific fear/greed sentiment; the ECB package publishes official daily euro reference rates. These are contextual market-structure inputs, not execution-grade direct market access.
5. **Official macro and direct news access**: Fed, ECB, and Bank of England official feeds supply primary central-bank information; BBC, Guardian, France 24, CNBC, MarketWatch, Al Jazeera, Bloomberg, FT, NPR, New York Times, Washington Post, CBC, ABC Australia, NHK, Japan Times, SCMP, Times of India, The Hindu, Euronews, UN News, DW, G1, Clarin, Arab News, Channel NewsAsia, Bangkok Post, Vanguard Nigeria, El Pais, and ANSA broaden direct regional/world coverage; OilPrice, FreightWaves, gCaptain, Hellenic Shipping News, and Seeking Alpha deepen commodity, shipping, freight, and market coverage; the Treasury yield curve adds 2Y/10Y/30Y benchmarks, curve spreads, and inversion/flat/normal shape for rates correlation, while FiscalData Treasury bill/note/bond/TIPS/FRN auction packages add official auction calendars, high yields/rates/prices, bid-to-cover demand, dealer/indirect/direct takedown, and auction-demand MSA; FRED packages cover Treasury yields/spreads, SOFR and fed funds, CPI/PCE inflation, labor, GDP/industrial production/consumption/housing, financial conditions, credit spreads, VIX, FX, crude oil, and natural gas; SEC EDGAR packages cover official filings for 59 liquid companies plus market-wide near-real-time 8-K material events, Form 4 insider transactions, 10-Q/10-K results, Schedule 13D ownership events, and S-1 registration filings, including item classifications, filing links, issuer/reporting-owner grouping, and issuer/ticker correlation keys; CAISO real-time power prices expose NP15/SP15/ZP26 five-minute LMPs with congestion components and UTC-day key levels; NYISO integrated real-time prices expose New York zones and external interfaces with loss/congestion components, cross-zone spreads, and operating-day key levels; Elexon market-index prices expose APX/N2EX Great Britain wholesale power prices and volumes with UTC-day key levels, while Elexon system prices expose balancing cash-out prices, imbalance direction, accepted actions, and settlement-day key levels; Elexon generation mix exposes five-minute fuel-level supply, interconnector imports/exports, storage pumping, and output key levels; IESO zonal prices expose Ontario loss/congestion components and same-interval cross-zone transmission spreads; EIA Weekly Petroleum Status Report packages cover petroleum inventory/supply/demand balance, crude/gasoline/distillate stocks, refinery activity, gasoline production, petroleum trade flows, and crude import origins with PADD/country-aware geography, week/year comparisons, key levels, and energy-fundamentals MSA.
6. **Options and market-structure inputs**: Yahoo chart packages derive one-year daily-bar key levels for commodity futures, indexes, rates, FX, and crypto. `marketStructureAnalysis.alias` is explicitly `MSA` and includes both moving-average state (20/50/200-day) and market-structure signals (higher highs/lows, trend, support/resistance, pivot, ATR, volatility). Yahoo options packages derive nearest-expiry positioning for major ETFs/indexes, including open-interest walls, max pain, put/call ratios, ATM implied volatility, and expected-move levels.

Correlation is agent-facing rather than hidden in comments. Entities carry normalized `analysisDomains`, `correlationKeywords`, `correlationKeys`, `relatedLayers`, location confidence/precision, event geography caveats, and asset-class metadata. Global entity search now matches nested properties as well as labels/IDs, MCP search results include compact correlation summaries, and the MCP tool `correlate_trading_signals` combines property-aware search, correlation-key intersection, configured related-layer lookup, and haversine proximity over the currently streamed snapshot. This lets an agent connect, for example, an Iran oil headline to GDELT events, crude key levels, energy options positioning, Baltic/maritime traffic, navigation faults, power infrastructure, and weather/disaster layers while preserving uncertainty about geography and data freshness.

The embedded headline gazetteer is generated solely from public-domain Natural Earth places; provenance and the country-capital proxy caveat are recorded in `crates/wwv-ingest/data/news_places.NOTICE`. Yahoo endpoints are unofficial public endpoints and may rate-limit or change without notice. The runtime caches the Yahoo consent crumb/cookie across sources, falls back between query hosts, and treats these packages as trading context rather than authoritative execution-grade market data. GDELT geography uses GDELT/CAMEO/FIPS-style actor/location codes; coordinates are the reliable cross-system join key when country-code vocabularies differ.

## Names and semantic visualization

Every synchronized package is post-processed by `tools/enrich_source_presentation.py` before it is committed or loaded:

- technical ArcGIS/database layer names are cleaned into unique human-readable display names without changing stable plugin IDs;
- every package uses billboard rendering with one of the semantic SVG-derived PNG markers in `web/icons/semantic/` (aviation, civic, communications, conflict, economic, education, energy, environment, hazard, health, infrastructure, marine, recreation, space, transport, water, or a deliberate neutral generic marker);
- semantic color, white tinting, explicit scale, geometry-aware size reduction, and cluster distance are written into the manifest `rendering` contract;
- portal-discovery labels are used only as supporting evidence, reducing confident wrong classifications when harvested catalog metadata is noisy;
- package README titles are aligned with the final runtime display name so each repo-ready source directory carries the same proper name.

Line and polygon services still use representative points because the upstream flat `GeoEntity` contract is point-like; their rendering scale/cluster distance is adjusted to acknowledge that they represent larger geometries.

## Activation controls

```bash
WWV_ENABLE_LIVE_INGEST=true
WWV_DATA_SOURCE_DIRS=data-sources:/opt/wwv-private-sources
WWV_DATA_SOURCE_PROFILE=core        # default; also: generated, community, all, or comma-separated profiles
WWV_ENABLED_SOURCES=earth.nasa-eonet-events,arcgis.example.l0
WWV_DISABLED_SOURCES=earth.opensky-aircraft
WWV_SOURCE_HTTP_TIMEOUT_MS=30000
WWV_INGEST_CONCURRENCY=8
```

Default activation is `core` because `all` may mean 1000+ independent network feeds. Generated and community sources are fully integrated and discoverable in the manifest catalog, but polling is opt-in so operators control bandwidth, rate limits, memory, and entity budgets. `WWV_ENABLED_SOURCES` can activate individual generated/community sources without enabling a whole profile.

## Runtime catalog state

`GET /api/data-sources/catalog` returns the configured source roots/profile plus `activeIds`, `inactiveIds`, `disabledIds`, and counts. Inactive IDs are still present in `/api/plugins/manifests` for discovery; only active IDs are polled.

## Repository-per-source layout

A source repository contains at minimum:

```text
plugin.json   # runtime manifest and parser/config contract
README.md     # provenance, license pointer, update and integration instructions
```

`tools/materialize_source_repos.py` copies package directories into standalone local git repositories and initializes each with a private-ready layout. Bulk GitHub provisioning is deliberately separate because creating user/organization repositories requires appropriate permissions and approval; no public repositories are created by these tools.

Recommended private naming convention:

```text
wwv-source-<slug>
```


## Redistribution license matrix

`tools/generate_license_matrix.py` writes the repository-root `sources-license-matrix.csv` with the exact columns `id, license, redistributable, attribution, notes`. It deterministically selects the 200 highest-frequency packages in the active `core` polling profile (poll interval, then package id) so the most-polled sources are reviewed first. Classification is conservative: affirmative open licenses are `y`, market/exchange content is `n` unless separate permission exists, and vague “public/open data” metadata remains `unknown` rather than being treated as redistribution permission. The family-level hand review supporting the initial matrix is recorded in `docs/research/source-license-review-2026-12-14.md`.

Regenerate and validate after source synchronization:

```bash
python3 tools/generate_license_matrix.py
python3 tools/test_generate_license_matrix.py
```

## Updating sources as WorldWideView evolves

The synchronization path is:

```bash
python3 tools/generate_core_sources.py       # first-party curated packages
python3 tools/generate_news_places.py        # embedded transparent news-place gazetteer when refreshing it
python3 tools/harvest_arcgis_sources.py      # generated ArcGIS long-tail catalog
python3 tools/harvest_socrata_sources.py     # validated Socrata catalog
python3 tools/harvest_opendatasoft_sources.py # validated OpenDataSoft catalog
python3 tools/harvest_ckan_arcgis_sources.py  # CKAN ArcGIS supplement
python3 tools/harvest_ckan_open_sources.py   # CKAN open files/DataStore/WFS supplement
python3 tools/harvest_europa_sources.py      # data.europa.eu distributions
python3 tools/sync_data_sources.py           # all generated catalogs plus name/visual enrichment
cargo test -p wwv-ingest
```

When the Rust entity, manifest, validation, rendering, or streaming contract changes, update the generator templates and format adapters together, rerun `sync_data_sources.py`, and validate with `cargo test -p wwv-ingest`. Because generated packages are deterministic manifests rather than copied parser code, most platform upgrades can be propagated across all 1000+ packages by changing one generator or adapter and resynchronizing.


## Ingest reliability operations

`GET /api/health/ingest-slo` aggregates active-source health into availability/freshness percentages, category and source-family rollups, machine-readable error classes, and worst-first source rows. `/ingest-slo.html` renders the same data as a live operations dashboard and refreshes every ten seconds.

Malformed-row quarantine is enabled by default. Generic CSV/JSON rows with missing or invalid coordinates are skipped instead of poisoning the valid remainder of a payload, with up to 100 rows per payload appended as structured JSONL under `runtime/ingest-quarantine/<plugin>/<yyyymmdd>.jsonl`; whole malformed payloads write a capped UTF-8 prefix. Set `WWV_INGEST_QUARANTINE_MODE=off` to disable writes or `WWV_INGEST_QUARANTINE_DIR` to relocate them. Quarantined rows are operational diagnostics, not redistribution-safe data copies.

## Credentials and compliance

- No API keys or secrets are committed.
- Keyed sources declare `requires.envVars` and `dataSource.auth`; missing credentials cause a clean skip rather than a startup failure.
- Respect upstream rate limits, licenses, attribution, and terms. Generated ArcGIS manifests link back to their item pages and preserve owner metadata.
- Poll intervals are conservative by default. High-frequency feeds are limited to sources designed for frequent public access.

## Current package families

Current synchronized catalog: **29,633 packages** (2936 curated core + 19175 generated ArcGIS + 1347 validated Socrata + 168 generated USGS water + 3073 validated OpenDataSoft + 269 CKAN ArcGIS + 1972 validated CKAN open resources + 693 validated data.europa.eu distributions), generated from 22444 discovered candidate ArcGIS services, 4038 geospatial-looking Socrata datasets, 2912 OpenDataSoft geospatial candidates, 30388 CKAN open-resource candidates, and 2140 European resource candidates. 29,629 are loadable without optional API keys; NASA FIRMS and OpenAQ are key-gated.


- `data-sources/core`: curated high-value global/near-global feeds such as geolocated GDELT news events, thematic Google/Yahoo market news, commodity/index key levels, options positioning, earthquakes/ISS (native built-ins), NASA EONET, NOAA alerts/buoys/tides/aurora, GDACS, OpenSky, ADS-B aggregators, Launch Library, PeeringDB, RIPE Atlas, OurAirports, WRI power plants, Natural Earth, submarine cable landing points, UNESCO, World Bank, optional NASA FIRMS, and optional OpenAQ.
- `data-sources/generated`: machine-generated ArcGIS FeatureServer packages spanning hazards, weather, environment, ocean, infrastructure, aviation, conflict/security, human geography, economy, space, and science.
- `data-sources/generated-opendatasoft`: validated point-bearing OpenDataSoft datasets, capped at 5000 exported records per poll.
- `data-sources/generated-ckan-arcgis`: incremental CKAN-catalogued ArcGIS services deduplicated against the primary ArcGIS harvest.
- `data-sources/generated-ckan-open`: validated direct GeoJSON/CSV/JSON/KML/KMZ resources, supported zipped CSV/JSON/GeoJSON files, CKAN DataStore tabular exports, and WFS services whose feature requests are rewritten to bounded GeoJSON responses.
- `data-sources/generated-europa`: validated data.europa.eu distributions across European national/regional catalogs, including direct files and GeoJSON-capable WFS services.
- `data-sources/community`: reserved for independently maintained private source repositories.


## High-capacity on-demand runtime

The catalog is intentionally much larger than the number of sources a browser should poll or render simultaneously. Use:

```bash
./tools/run_high_capacity.sh
```

The script sets `WWV_DATA_SOURCE_PROFILE=on-demand` (no directory profile match), enables a small starter list through `WWV_ENABLED_SOURCES`, compacts `/api/layers` to active/native manifests, caps websocket bootstrap entities through `WWV_STREAM_INITIAL_ENTITY_CAP`, lowers the default browser entity budget through `WWV_DEFAULT_LAYER_ENTITY_BUDGET`, and raises ingest concurrency for the sources that are active. Additional layers are activated through the data-source catalog search and `/api/data-sources/{id}/activate` without rescanning the package tree.

Useful overrides:

- `WWV_ENABLED_SOURCES`: comma-separated startup source IDs.
- `WWV_STREAM_INITIAL_ENTITY_CAP`: maximum bootstrap entities in one websocket `ready` frame (`0` keeps the historical unbounded payload; use a small positive value to constrain it).
- `WWV_STREAM_LAYER_ENTITY_CAP`: maximum entities sent per subscribed layer in websocket `data` frames (`0` keeps unbounded compatibility).
- `WWV_DEFAULT_LAYER_ENTITY_BUDGET`: default entities retained per browser layer before deterministic thinning.
- `WWV_COMPACT_MANIFEST_CATALOG=true`: browser fetches only active/native manifests; inactive discovery uses `/api/data-sources/search`.
- `WWV_AUTO_ENABLE_ACTIVE_SOURCES`: force browser auto-enable on/off.
- `WWV_AUTO_ENABLE_ACTIVE_SOURCE_LIMIT`: when the explicit boolean is unset, active sources auto-enable only up to this count (default 200).
- `WWV_INGEST_CONCURRENCY`: simultaneous upstream fetches.
- `WWV_ALLOW_UNAUTHENTICATED_LOCAL`: literal-loopback-IP-only escape hatch used by the launcher when no `DATABASE_URL` account system exists; never enable it on a shared/public instance.

Do not use `WWV_DATA_SOURCE_PROFILE=all` for browser operation at current catalog scale; reserve it for offline validation or specialized backfill workers.
