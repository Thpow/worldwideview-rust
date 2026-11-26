# WY Ecoregion Provinces

WorldWideView Rust data-source package for `arcgis.2c123354a4bb.l0`.

ArcGIS FeatureServer layer 'WY_Ecoregion_Provinces' from 'WY_Ecoregion_Provinces'. Dominant tree species by ecoregion province, Wyoming, 2015. Derived from EVALIDator for the Rocky Mountain Research Station's Forest Inventory and Analysis Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c123354a4bb405cb2f47237dd2693eb
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/WY_Ecoregion_Provinces/FeatureServer
- Layer: `WY_Ecoregion_Provinces` (`esriGeometryPolygon`)
- Owner: `USFS_RMRS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
