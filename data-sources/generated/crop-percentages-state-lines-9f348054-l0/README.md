# Crop Percentages — state lines

WorldWideView Rust data-source package for `arcgis.9f348054793a.l0`.

ArcGIS FeatureServer layer 'state_lines' from 'Crop_Percentages'. Crops as a percent of the total LAND available at the county-level. Land, does not include water area in the county. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9f348054793a4ff4bedbc567a99a2325
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/TRY_AGAIN_Export_to_AGOL_gdb/FeatureServer
- Layer: `state_lines` (`esriGeometryPolygon`)
- Owner: `nicho855_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
