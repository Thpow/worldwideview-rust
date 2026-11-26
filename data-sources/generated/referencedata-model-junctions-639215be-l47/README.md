# Reference Data — Model Junctions

WorldWideView Rust data-source package for `arcgis.639215be0e34.l47`.

ArcGIS FeatureServer layer 'Model Junctions' from 'ReferenceData'. Basemap/reference data for use with watershed modeling results map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=639215be0e3446ff84b0eca9fdc2e8f0
- Service: https://services2.arcgis.com/Kuf0uTOqI2C0lE9a/arcgis/rest/services/ReferenceData/FeatureServer
- Layer: `Model Junctions` (`esriGeometryPoint`)
- Owner: `DiraCRWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
