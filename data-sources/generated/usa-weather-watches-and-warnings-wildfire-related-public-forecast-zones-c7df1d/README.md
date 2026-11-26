# USA Weather Watches and Warnings (Wildfire Related) — Public Forecast Zones (rpham@wedgewood-inc.com)

WorldWideView Rust data-source package for `arcgis.a970909ca2c0.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'USA Weather Watches and Warnings (Wildfire Related)'. A live data feed from the National Weather Service containing official weather warnings, watches, and advisory statements for the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a970909ca2c04c52b8cc4fa56189873f
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `rpham@wedgewood-inc.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
