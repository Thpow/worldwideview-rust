# Nonemployer Statistics (NES) 2022

WorldWideView Rust data-source package for `arcgis.05a05a23ad48.l0`.

ArcGIS FeatureServer layer 'US' from 'Nonemployer Statistics (NES) 2022'. This layer contains the latest release of data from the U.S. Census Bureau’s Nonemployer Statistics program, which includes data on self-employed persons at the 2-digit North American Industry Classification System (NAICS) codes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05a05a23ad484db1ac94580d5769d456
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/CENSUS_ECON_NES_2022_gdb_view/FeatureServer
- Layer: `US` (`esriGeometryPolygon`)
- Owner: `Census_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
