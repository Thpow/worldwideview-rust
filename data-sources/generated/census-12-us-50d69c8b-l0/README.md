# CENSUS_12: US

WorldWideView Rust data-source package for `arcgis.50d69c8be032.l0`.

ArcGIS FeatureServer layer 'US' from 'CENSUS_12'. Census 12 - ACS 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=50d69c8be03248f0829c439616c84245
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/CENSUS_12/FeatureServer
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
