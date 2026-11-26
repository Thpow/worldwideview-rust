# Events Ordered by Size and Severity (Fresno Co. Forecast Zones) — Public Forecast Zones

WorldWideView Rust data-source package for `arcgis.479c1a0df9f5.l1`.

ArcGIS FeatureServer layer 'Public Forecast Zones' from 'Events Ordered by Size and Severity (Fresno Co. Forecast Zones)'. Filtered by zone codes: CAZ300, CAZ301, CAZ302, CAZ304, CAZ305, CAZ306, CAZ307, CAZ308, CAZ311, CAZ312, CAZ319, CAZ320, CAZ325, CAZ326, CAZ327, CAZ328, & CAZ329. Data feed from the National Weather Service containing official weather warnings, watches, and advisory statements for the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=479c1a0df9f541758677aec1ca513d82
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NWS_Watches_Warnings_v1/FeatureServer
- Layer: `Public Forecast Zones` (`esriGeometryPolygon`)
- Owner: `COF_EOC_PROD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
