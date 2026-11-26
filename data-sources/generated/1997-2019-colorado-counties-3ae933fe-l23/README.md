# Colorado Counties

WorldWideView Rust data-source package for `arcgis.3ae933fefde0.l23`.

ArcGIS FeatureServer layer 'Colorado Counties' from '1997_2019'. Aerial Detection Survey data from the USDA Forest Service from 1997 to 2019

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3ae933fefde04ba9b83bc31bf3e2b734
- Service: https://services7.arcgis.com/7EYs6KMa4rSDmllk/arcgis/rest/services/1997_2019/FeatureServer
- Layer: `Colorado Counties` (`esriGeometryPolygon`)
- Owner: `eecourt09091981`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
