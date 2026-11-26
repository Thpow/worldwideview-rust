# Hurricane Evac Zones: HurricaneEvac_Zones

WorldWideView Rust data-source package for `arcgis.9972e0bd2ab1.l0`.

ArcGIS FeatureServer layer 'HurricaneEvac_Zones' from 'Hurricane Evac Zones'. Texas coastal hurricane evacuation zones from Matagorda to Galveston Bays. Dataset includes Galveston and portions of Houston metro areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9972e0bd2ab14d6a86c139cf1bc4910e
- Service: https://services.arcgis.com/su8ic9KbA7PYVxPS/arcgis/rest/services/HurricaneEvac_Zones/FeatureServer
- Layer: `HurricaneEvac_Zones` (`esriGeometryPolygon`)
- Owner: `HarrisCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
