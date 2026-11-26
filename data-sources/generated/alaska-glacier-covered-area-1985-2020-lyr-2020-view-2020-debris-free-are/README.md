# 2020 Debris Free Area

WorldWideView Rust data-source package for `arcgis.ee1cdfcb11b0.l2`.

ArcGIS FeatureServer layer '2020 Debris Free Area' from 'Alaska_Glacier_Covered_Area_1985_2020_LYR_2020_VIEW'. This view layer shows glacier areas in 2020. This layer is meant exclusively for use in the Alaska's Changing Glaciers StoryMap. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee1cdfcb11b04f12914103c9911d46cf
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/Alaska_Glacier_Covered_Area_1985_2020_LYR_2020_VIEW/FeatureServer
- Layer: `2020 Debris Free Area` (`esriGeometryPolygon`)
- Owner: `mebyrne@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
