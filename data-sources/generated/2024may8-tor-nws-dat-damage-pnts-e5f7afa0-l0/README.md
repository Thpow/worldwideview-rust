# 2024May8 tor — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.e5f7afa08e95.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from '2024May8_tor'. Information from the NWS Tulsa damage survey of the tornadoes that occurred on May 8, 2024

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5f7afa08e954eac8c01407058ebd106
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2024May8_tor/FeatureServer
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
