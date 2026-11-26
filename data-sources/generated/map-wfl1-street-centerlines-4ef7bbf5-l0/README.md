# Map — street centerlines

WorldWideView Rust data-source package for `arcgis.4ef7bbf50fe1.l0`.

ArcGIS FeatureServer layer 'street_centerlines' from 'Map_WFL1'. Web map showing vacant and underdeveloped properties within the urban service area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ef7bbf50fe1401f8fdb38993e21effb
- Service: https://services6.arcgis.com/BWss3QchpgiQNW02/arcgis/rest/services/Map_WFL1/FeatureServer
- Layer: `street_centerlines` (`esriGeometryPolyline`)
- Owner: `Quinn.Tracy_CBJ_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
