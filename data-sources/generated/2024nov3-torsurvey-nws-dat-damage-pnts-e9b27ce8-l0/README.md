# 2024Nov3 torsurvey — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.e9b27ce89e56.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from '2024Nov3_torsurvey'. Damage survey information for the November 3, 2024 tornado event

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9b27ce89e564e3cb6cfafcb51119bd8
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2024Nov3_torsurvey/FeatureServer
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
