# City Limits (GIS Publisher COSS)

WorldWideView Rust data-source package for `arcgis.48d387963914.l12`.

ArcGIS FeatureServer layer 'CityLimits' from 'City Limits'. The purpose of this dataset is to represent the City's boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48d387963914411184c04ab414fca394
- Service: https://services5.arcgis.com/buITjRsK0rZsAXbQ/arcgis/rest/services/CityLimits/FeatureServer
- Layer: `CityLimits` (`esriGeometryPolygon`)
- Owner: `GISPublisher_COSS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
