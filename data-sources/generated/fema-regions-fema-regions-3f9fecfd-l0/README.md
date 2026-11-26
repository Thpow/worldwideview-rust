# FEMA Regions: FEMA_Regions

WorldWideView Rust data-source package for `arcgis.3f9fecfdc4fc.l0`.

ArcGIS FeatureServer layer 'FEMA_Regions' from 'FEMA Regions'. Federal Emergency Management Agency (FEMA) Regional jurisdictions across the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f9fecfdc4fc4c3cbd8f55c45fec0566
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/FEMA_Regions/FeatureServer
- Layer: `FEMA_Regions` (`esriGeometryPolygon`)
- Owner: `NWS.GIW_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
