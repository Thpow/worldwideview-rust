# Flood Fatality

WorldWideView Rust data-source package for `arcgis.fe788f350209.l0`.

ArcGIS FeatureServer layer 'Flood Fatality' from 'WV_Flood_Fatalities_DeadlyDisasters_20260206'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fe788f35020947d7af4a8429f71a64b6
- Service: https://services1.arcgis.com/cTNi34MxOdcfum3A/arcgis/rest/services/Updated_Flood_Fatalities_WFL1/FeatureServer
- Layer: `Flood Fatality` (`esriGeometryPoint`)
- Owner: `kib00013_WVU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
