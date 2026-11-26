# Reported Storms — NOAA Tornado Storm Reports (24 hours)

WorldWideView Rust data-source package for `arcgis.300e85c2ec3d.l1`.

ArcGIS FeatureServer layer 'NOAA TORNADO Storm Reports (24 hours)' from 'Reported Storms'. This layer contains continuously updated U.S. tornado reports, wind storm reports and hail storm reports for Maryland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=300e85c2ec3d4d7fa12b15b57d1fca15
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_storm_reports_v1/FeatureServer
- Layer: `NOAA TORNADO Storm Reports (24 hours)` (`esriGeometryPoint`)
- Owner: `marshall.stevenson1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
