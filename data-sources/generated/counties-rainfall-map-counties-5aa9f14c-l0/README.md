# counties rainfall map — Counties

WorldWideView Rust data-source package for `arcgis.5aa9f14cb838.l0`.

ArcGIS FeatureServer layer 'Counties' from 'counties_rainfall_map'. County boundaries for use in Rainfall Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5aa9f14cb8384788b8599787de710c9c
- Service: https://services7.arcgis.com/Q6vsXnxTnYcWB7qg/arcgis/rest/services/counties_rainfall_map/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `mdowning_gbra`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
