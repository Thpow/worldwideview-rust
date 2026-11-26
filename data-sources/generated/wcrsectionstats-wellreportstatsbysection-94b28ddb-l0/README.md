# WCR Section Stats — Well Report Stats By Section

WorldWideView Rust data-source package for `arcgis.94b28ddb27d4.l0`.

ArcGIS FeatureServer layer 'WellReportStatsBySection' from 'WCRSectionStats'. This feature class represents well statistics for different well use categories. This polygon feature class is based on the Public Land Survey System (PLSS) sections, and summarizes the well count, as well as average, minimum, and maximum well depths for domestic, irrigation, industrial, public supply, and monitoring wells. This PLSS section layer 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=94b28ddb27d444e99af37495ed086745
- Service: https://services.arcgis.com/aa38u6OgfNoCkTJ6/arcgis/rest/services/WCRSectionStats/FeatureServer
- Layer: `WellReportStatsBySection` (`esriGeometryPolygon`)
- Owner: `ETL_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
