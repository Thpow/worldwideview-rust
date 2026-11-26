# 2025APR02 tor — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.49aca83b0854.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from '2025APR02_tor'. Tornado damage survey data for the April 2, 2025 tornadoes in NWS Tulsa area

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49aca83b085445f0b31b50af616ab6ad
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2025APR02_tor/FeatureServer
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
