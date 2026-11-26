# Internet Connectivity in the United States — State

WorldWideView Rust data-source package for `arcgis.13f6e3ed9f7d.l0`.

ArcGIS FeatureServer layer 'State' from 'Internet Connectivity in the United States'. Internet access is important because it expands educational opportunities, boosts the economy, increases healthcare access, and keeps us connected. However, not everyone is connected. In fact, on average 9.6% of people in the United States have access to the internet. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13f6e3ed9f7d4faa97a5ddb522c37af1
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/ACS_Internet_Connectivity_Boundaries/FeatureServer
- Layer: `State` (`esriGeometryPolygon`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
