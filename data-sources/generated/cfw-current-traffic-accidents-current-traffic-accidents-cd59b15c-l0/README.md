# CFW Current Traffic Accidents: Current Traffic Accidents

WorldWideView Rust data-source package for `arcgis.cd59b15ca869.l0`.

ArcGIS FeatureServer layer 'Current Traffic Accidents' from 'CFW Current Traffic Accidents'. Listing of current active traffic accidents within the City of Fort Worth streets. Dataset updated every 5 minutes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd59b15ca8694393bf9c27004ef77b95
- Service: https://services5.arcgis.com/3ddLCBXe1bRt7mzj/arcgis/rest/services/CFW_Current_Traffic_Accidents/FeatureServer
- Layer: `Current Traffic Accidents` (`esriGeometryPoint`)
- Owner: `CFW_AGOL_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
