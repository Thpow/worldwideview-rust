# FEMA Flood Zone

WorldWideView Rust data-source package for `arcgis.6c7e31bafe92.l0`.

ArcGIS FeatureServer layer 'FEMA_FloodZone' from 'FEMA Flood Zone'. FEMA Flood Zones in Essex County, VA

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6c7e31bafe924823b0d049a7f74a340b
- Service: https://services7.arcgis.com/hPGyuBCaFm583AVs/arcgis/rest/services/FEMA_FloodZone/FeatureServer
- Layer: `FEMA_FloodZone` (`esriGeometryPolygon`)
- Owner: `susanne.joy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
