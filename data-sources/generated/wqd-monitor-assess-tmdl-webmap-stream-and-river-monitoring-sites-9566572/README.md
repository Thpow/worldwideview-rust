# WQD Monitor Assess TMDL WebMap — Stream and River Monitoring Sites

WorldWideView Rust data-source package for `arcgis.9566572ec058.l0`.

ArcGIS FeatureServer layer 'Stream and River Monitoring Sites' from 'WQD_Monitor_Assess_TMDL_WebMap'. This map displays surface water monitoring sites where WDEQ has collected data in rivers, lakes, and reservoirs. It also displays assessment units (waterbody segments that have been assessed to determine whether the water quality is supporting designated uses). It also displays watersheds for which TMDLs have been completed. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9566572ec05849cdb0b5a980802301f8
- Service: https://services6.arcgis.com/TtxLb6QYNGSSARuk/arcgis/rest/services/WQD_Monitor_Assess_TMDL_WebMap/FeatureServer
- Layer: `Stream and River Monitoring Sites` (`esriGeometryPoint`)
- Owner: `joanna.harter`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
