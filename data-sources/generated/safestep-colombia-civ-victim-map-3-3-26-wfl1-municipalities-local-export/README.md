# SafeStep Colombia Civ Victim Map 3 3 26 — Municipalities Local Export Features

WorldWideView Rust data-source package for `arcgis.2ee24f09a496.l1`.

ArcGIS FeatureServer layer 'Municipalities_Local_ExportFeatures' from 'SafeStep Colombia Civ Victim Map 3_3_26_WFL1'. First draft of map. Missing 40,000 datapoints due to join error. Need to troubleshoot for final product.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ee24f09a4964beab3c52f156b97ace6
- Service: https://services1.arcgis.com/uCzmkROI93nvI5HX/arcgis/rest/services/SafeStep_Colombia_Civ_Victim_Map_3_3_26_WFL1/FeatureServer
- Layer: `Municipalities_Local_ExportFeatures` (`esriGeometryPolygon`)
- Owner: `kericson_UNCCharlotte`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
