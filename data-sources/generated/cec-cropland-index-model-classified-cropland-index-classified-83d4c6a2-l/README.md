# CEC Cropland Index Model (Classified) — Cropland Index Classified

WorldWideView Rust data-source package for `arcgis.83d4c6a2e9b0.l69`.

ArcGIS FeatureServer layer 'Cropland_Index_Classified' from 'CEC Cropland Index Model (Classified)'. This is a classified version of the CEC Cropland Index Model, which has been partitioned into a high and low category. The high category is incorporated into the 2023 CEC Land-Use Screens as an exclusion in resource potential estimates for solar. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=83d4c6a2e9b04c0a925d5aa61d235437
- Service: https://services3.arcgis.com/bWPjFyq029ChCGur/arcgis/rest/services/Cropland_Index_Classified/FeatureServer
- Layer: `Cropland_Index_Classified` (`esriGeometryPolygon`)
- Owner: `tdavid_CAEnergy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
