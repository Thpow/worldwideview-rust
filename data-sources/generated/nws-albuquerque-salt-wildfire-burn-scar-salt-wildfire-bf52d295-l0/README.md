# NWS Albuquerque - Salt Wildfire Burn Scar — Salt Wildfire

WorldWideView Rust data-source package for `arcgis.bf52d2953160.l0`.

ArcGIS FeatureServer layer 'Salt_Wildfire' from 'NWS Albuquerque - Salt Wildfire Burn Scar'. This is the wildfire perimeter of the Salt wildfire located south of Ruidoso, NM. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf52d29531604ba6925c1a7f040ea9e8
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Salt_Wildfire/FeatureServer
- Layer: `Salt_Wildfire` (`esriGeometryPolygon`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
