# 2024Apr26 tor — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.3d715b4ce51a.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from '2024Apr26_tor'. NWS Tulsa tornado damage survey data for April 26, 2024

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d715b4ce51a49bd80b994c0ff2b370b
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2024Apr26_tor/FeatureServer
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
