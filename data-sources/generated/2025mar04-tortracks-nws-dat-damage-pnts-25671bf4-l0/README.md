# 2025MAR04 tortracks — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.25671bf4f97e.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from '2025MAR04_tortracks'. NWS Tulsa damage survey data for March 4, 2025

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25671bf4f97e42c9ba7b3d510c01d360
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2025MAR04_tortracks/FeatureServer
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
