# FFS fiResponse Current Wildfires

WorldWideView Rust data-source package for `arcgis.a46e19ea8299.l0`.

ArcGIS FeatureServer layer 'ERESPONSE_FL.dbo.EXT_FL_CURRENT_WILDFIRES_V' from 'FFS_fiResponse_Current_Wildfires'. Current wildfires in Florida Forest Service fiResponse deployment.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a46e19ea8299477db63b337834e05f8c
- Service: https://services6.arcgis.com/eWXuVNWo2CeQsfkn/arcgis/rest/services/FFS_fiResponse_Current_Wildfires/FeatureServer
- Layer: `ERESPONSE_FL.dbo.EXT_FL_CURRENT_WILDFIRES_V` (`esriGeometryPoint`)
- Owner: `spainpublish_technosylva`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
