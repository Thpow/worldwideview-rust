# NWS Albuquerque - Seven Cabins USGS

WorldWideView Rust data-source package for `arcgis.3a02f0444811.l0`.

ArcGIS FeatureServer layer 'SevenCabins_USGS' from 'NWS Albuquerque - Seven Cabins USGS'. The Seven Cabins Wildfire USGS post-burn flash flood and debris flow risk. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a02f0444811488488d15ca6e3328beb
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/SevenCabins_USGS/FeatureServer
- Layer: `SevenCabins_USGS` (`esriGeometryPolygon`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
