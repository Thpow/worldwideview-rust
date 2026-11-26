# USA Weather Watches and Warnings — Public Forecast Zones (esri observations)

WorldWideView Rust data-source package for `arcgis.8d13aa4432c0.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'USA Weather Watches and Warnings'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d13aa4432c04a40b8c0e63462ceaa9b
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `esri_observations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
