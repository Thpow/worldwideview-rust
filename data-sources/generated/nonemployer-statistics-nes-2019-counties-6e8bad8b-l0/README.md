# Nonemployer Statistics (NES) 2019 — Counties

WorldWideView Rust data-source package for `arcgis.6e8bad8b592d.l0`.

ArcGIS FeatureServer layer 'COUNTIES' from 'Nonemployer Statistics (NES) 2019'. This layer contains the latest release of data from the U.S. Census Bureau’s Nonemployer Statistics program, which includes data on self-employed persons at the 2-digit North American Industry Classification System (NAICS) codes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e8bad8b592d459c9c042b8bfb845ed1
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/Nonemployer_Statistics_(NES)_2019/FeatureServer
- Layer: `COUNTIES` (`esriGeometryPolygon`)
- Owner: `Census_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
