# Base Stormwater — Manholes

WorldWideView Rust data-source package for `arcgis.47e78b7aaad3.l18`.

ArcGIS FeatureServer layer 'Manholes' from 'Base Stormwater'. stormwater utilities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47e78b7aaad34c8a8ddea20de325b0b3
- Service: https://services6.arcgis.com/xfm0cFP0ktvX4bq3/arcgis/rest/services/Stormwater/FeatureServer
- Layer: `Manholes` (`esriGeometryPoint`)
- Owner: `CityofRidgefield`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
