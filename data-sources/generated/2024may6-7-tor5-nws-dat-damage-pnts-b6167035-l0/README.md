# 2024May6 7 tor5 — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.b61670353fe6.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from '2024May6_7_tor5'. Information from the NWS Tulsa May 6-7, 2024 tornado damage survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b61670353fe64f84bd85406602fd3244
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2024May6_7_tor5/FeatureServer
- Layer: `nws_dat_damage_pnts` (`esriGeometryPoint`)
- Owner: `NWS.TSA_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
