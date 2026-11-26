# National Weather Service Heat Watches and Warnings — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.8d975bd9dd25.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'National Weather Service Heat Watches and Warnings'. A live data feed from the National Weather Service containing official heat-related weather warnings, watches, and advisory statements for the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d975bd9dd254df3a87b4fae3de13fd5
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `esri_climatesolutions`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
