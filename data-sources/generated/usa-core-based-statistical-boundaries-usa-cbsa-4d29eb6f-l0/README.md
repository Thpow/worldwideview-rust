# USA Core Based Statistical Boundaries — usa cbsa

WorldWideView Rust data-source package for `arcgis.4d29eb6f07e9.l0`.

ArcGIS FeatureServer layer 'usa_cbsa' from 'USA Core Based Statistical Boundaries'. U.S. Core Based Statistical Areas provides the names, types, populations, and 2010 U.S. Census demographic information for the core based statistical areas of the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d29eb6f07e94b669c0b90c2aa267100
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/usa_cbsa/FeatureServer
- Layer: `usa_cbsa` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
