# NWS Albuquerque - South Fork Wildfire Burn Scar — South Fork Wildfire

WorldWideView Rust data-source package for `arcgis.fa861cee92f1.l0`.

ArcGIS FeatureServer layer 'South_Fork_Wildfire' from 'NWS Albuquerque - South Fork Wildfire Burn Scar'. This is the wildfire perimeter of the South Fork wildfire located near Ruidoso, NM. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fa861cee92f14710b368a44fbe7ad078
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/South_Fork_Wildfire/FeatureServer
- Layer: `South_Fork_Wildfire` (`esriGeometryPolygon`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
