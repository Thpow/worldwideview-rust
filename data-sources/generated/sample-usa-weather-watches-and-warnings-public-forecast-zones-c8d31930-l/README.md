# Sample - USA Weather Watches and Warnings — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.c8d31930b665.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'Sample - USA Weather Watches and Warnings'. This SAMPLE layer of the National Weather Service data feed indicates a variety of weather warnings, watches, and advisory statements.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8d31930b66543de865cbf0c9d13743b
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_Sampler/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
