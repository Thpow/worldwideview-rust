# NWS Bay Area Watches and Warnings by Size and Severity — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.806e494073cf.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'NWS Bay Area Watches and Warnings by Size and Severity'. Layer based on filtering of NWS areas in Bay Area 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=806e494073cf4986bc7b178180014830
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `nancy.milholland_sfdem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
