# 2025Apr20 tor — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.5805e22b4526.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from '2025Apr20_tor'. Data from the damage survey for the tornado on April 20, 2025

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5805e22b45264480b4b1e1cb02b18460
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2025Apr20_tor/FeatureServer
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
