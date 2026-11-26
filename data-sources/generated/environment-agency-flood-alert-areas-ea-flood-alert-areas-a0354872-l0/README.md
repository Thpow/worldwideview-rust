# Environment Agency — EA Flood Alert Areas (Esri UK Content)

WorldWideView Rust data-source package for `arcgis.a035487266dd.l0`.

ArcGIS FeatureServer layer 'EA_Flood_Alert_Areas' from 'Environment Agency: Flood Alert Areas'. This is a polygon feature service created from the Environment Agency's Flood Alert Areas dataset

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a035487266dd4f37bc79cbd7454f36a7
- Service: https://services.arcgis.com/WQ9KVmV6xGGMnCiQ/arcgis/rest/services/EA_Flood_Alert_Areas/FeatureServer
- Layer: `EA_Flood_Alert_Areas` (`esriGeometryPolygon`)
- Owner: `EsriUKContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
