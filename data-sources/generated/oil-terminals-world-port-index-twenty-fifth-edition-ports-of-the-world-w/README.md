# Oil Terminals (World Port Index - Twenty Fifth Edition) — Ports of the World (WPI)

WorldWideView Rust data-source package for `arcgis.5d2311940495.l0`.

ArcGIS FeatureServer layer 'Ports of the World (WPI)' from 'Oil Terminals (World Port Index - Twenty Fifth Edition)'. Oil Terminals as listed in the World Port Index Web map and Feature Layer. This layer provides the location, characteristics, known facilities, and available services of ports that have an oil terminal.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d23119404954283bccb79c318659005
- Service: https://services9.arcgis.com/j1CY4yzWfwptbTWN/arcgis/rest/services/WorldPortIndex_WFL1/FeatureServer
- Layer: `Ports of the World (WPI)` (`esriGeometryPoint`)
- Owner: `spk578`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
