# Chevron 100 — TWI POWC Long-Term Monitoring Sites

WorldWideView Rust data-source package for `arcgis.00934bc8e769.l2`.

ArcGIS FeatureServer layer 'TWI POWC Long-Term Monitoring Sites' from 'Chevron 100 web map_WFL1'. Combination of SONRIS coastal use permits, separated by restoration activity, the results of a port Fourchon literature review of research activities as well as major government restoration activities (MP 2017). Also included is other useful information such as CRMS locations and water institute sampling locations. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00934bc8e7694219bdb1e4765ebcfa9f
- Service: https://services5.arcgis.com/u5yHfzprqJwnv49V/arcgis/rest/services/Chevron_100_web_map_WFL1/FeatureServer
- Layer: `TWI POWC Long-Term Monitoring Sites` (`esriGeometryPoint`)
- Owner: `tom.sevick`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
