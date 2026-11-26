# Watches Warnings and Advisories — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.9b67640191f9.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'Watches Warnings and Advisories'. A live data feed of from the National Weather Service indicating a variety of weather warnings, watches, and advisory statements.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b67640191f94cd8843ce67c69abb5d4
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/ArcGIS/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `marshall.stevenson1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
