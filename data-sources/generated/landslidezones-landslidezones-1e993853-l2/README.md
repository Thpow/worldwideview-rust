# Landslide Zones

WorldWideView Rust data-source package for `arcgis.1e9938531209.l2`.

ArcGIS FeatureServer layer 'LandslideZones' from 'LandslideZones'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1e993853120947a0a93230129073448d
- Service: https://services.arcgis.com/nFaSPZoTjS78xXjw/arcgis/rest/services/LandslideZones/FeatureServer
- Layer: `LandslideZones` (`esriGeometryPolygon`)
- Owner: `jleoncsl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
