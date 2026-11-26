# Wildfire RCP 8.5 — Wildfire 0

WorldWideView Rust data-source package for `arcgis.e96255400b84.l0`.

ArcGIS FeatureServer layer 'Wildfire_0' from 'Wildfire RCP 8.5'. Wildfire projections for Los Angeles County. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e96255400b844c939d6303b86d78d595
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Wildfire/FeatureServer
- Layer: `Wildfire_0` (`esriGeometryPolygon`)
- Owner: `RDhillon@cso.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
