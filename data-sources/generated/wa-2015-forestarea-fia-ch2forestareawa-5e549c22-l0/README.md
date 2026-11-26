# WA 2015 ForestArea FIA — Ch2 Forest Area WA

WorldWideView Rust data-source package for `arcgis.5e549c227cf5.l0`.

ArcGIS FeatureServer layer 'Ch2ForestAreaWA' from 'WA_2015_ForestArea_FIA'. FIA 2015 Washington, percent of land area classified as forest, by county.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e549c227cf540a8b2a3df695800a796
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/WA_2015_ForestArea_FIA/FeatureServer
- Layer: `Ch2ForestAreaWA` (`esriGeometryPolygon`)
- Owner: `USFS_PNW_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
