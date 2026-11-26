# Flood Zone Polys — FloodZones

WorldWideView Rust data-source package for `arcgis.0afb45147adc.l0`.

ArcGIS FeatureServer layer 'FloodZones' from 'FloodZonePolys'. Flood Zones published by the State of North Carolina

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0afb45147adc4d8c94252c720aa99d3e
- Service: https://services1.arcgis.com/23uf7jKvz6SRPFWJ/arcgis/rest/services/FloodZonePolys/FeatureServer
- Layer: `FloodZones` (`esriGeometryPolygon`)
- Owner: `szoellers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
