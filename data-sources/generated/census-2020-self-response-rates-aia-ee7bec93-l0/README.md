# Census 2020 Self-Response Rates — AIA

WorldWideView Rust data-source package for `arcgis.ee7bec934d92.l0`.

ArcGIS FeatureServer layer 'AIA' from 'Census 2020 Self-Response Rates'. Census 2020 Self-Response Rates updated daily for states, congressional districts, counties, tracts, places and American Indian areas in preliminary Census 2020 geography. Data and boundaries are from the US Census Bureau.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee7bec934d924eb28a60aeb5c57ec800
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Census_2020_Response_Rates/FeatureServer
- Layer: `AIA` (`esriGeometryPolygon`)
- Owner: `KyleRCco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
