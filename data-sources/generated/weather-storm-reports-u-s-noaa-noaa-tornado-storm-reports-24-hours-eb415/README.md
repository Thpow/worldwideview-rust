# Weather - Storm Reports U.S. (NOAA) — NOAA Tornado Storm Reports (24 hours)

WorldWideView Rust data-source package for `arcgis.eb415bf1d73c.l1`.

ArcGIS FeatureServer layer 'NOAA TORNADO Storm Reports (24 hours)' from 'Weather - Storm Reports U.S. (NOAA)'. This layer contains continuously updated U.S. tornado reports, wind storm reports and hail storm reports.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eb415bf1d73c470cb34ec641147d2d78
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_storm_reports_v1/FeatureServer
- Layer: `NOAA TORNADO Storm Reports (24 hours)` (`esriGeometryPoint`)
- Owner: `HSEMA_PPD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
