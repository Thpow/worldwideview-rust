# view of merged sheds UTM

WorldWideView Rust data-source package for `arcgis.29137015b736.l8`.

ArcGIS FeatureServer layer 'merged_sheds_UTM' from 'view_of_merged_sheds_UTM'. View layer of merged major and river basin watersheds for use in the SNEP StewMap dashboard. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29137015b73648d1abbf3d00a5ef34bc
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/view_of_merged_sheds_UTM/FeatureServer
- Layer: `merged_sheds_UTM` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
