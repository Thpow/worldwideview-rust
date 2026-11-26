# Landform Erosion Regimes (NLWv3) — NLW Landforms

WorldWideView Rust data-source package for `arcgis.0a41de257564.l0`.

ArcGIS FeatureServer layer 'NLW_v3_Landforms' from 'Landform Erosion Regimes (NLWv3)'. Climate moisture levels determine whether landforms are more subject to water runoff as an agent of erosion (moist climates), wind erosion (drier climates), and current glaciers (ice on the land surface). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a41de25756441c688cb9fd1e3f7d921
- Service: https://services1.arcgis.com/pf6KDbd8NVL1IUHa/arcgis/rest/services/Landform_Erosion_Regions_(NLWv3)/FeatureServer
- Layer: `NLW_v3_Landforms` (`esriGeometryPolygon`)
- Owner: `cfrye_landscape`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
