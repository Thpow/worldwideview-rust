# GM Runout Shapefile — basins

WorldWideView Rust data-source package for `arcgis.359e908abea6.l0`.

ArcGIS FeatureServer layer 'basins' from 'GM_RunoutShapefile'. USGS Post-Wildfire Debris-Flow Runout Hazard Assessment (PWFDF-R) Collection (updated 20260423) Wildfire can substantially alter the hydrologic response of watersheds to rainfall, and debris-flow activity is among the most destructive consequences of these events. To assist federal, state, and local agencies in planning for postfire hazards, the U.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=359e908abea64ee696f358cebeb5d814
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/GM_RunoutShapefile/FeatureServer
- Layer: `basins` (`esriGeometryPolygon`)
- Owner: `NWS.GJT_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
