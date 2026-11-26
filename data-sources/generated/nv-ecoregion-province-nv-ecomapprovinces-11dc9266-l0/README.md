# NV Ecoregion Province — NV Eco Map Provinces

WorldWideView Rust data-source package for `arcgis.11dc926656d0.l0`.

ArcGIS FeatureServer layer 'NV_EcoMapProvinces' from 'NV_Ecoregion_Province'. Dominant tree species by ecoregion province, Nevada, 2015. Derived from EVALIDator for the Rocky Mountain Research Station's Forest Inventory and Analysis Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=11dc926656d04b1080e4699fc7a6f665
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/NV_EcoMapProvinces/FeatureServer
- Layer: `NV_EcoMapProvinces` (`esriGeometryPolygon`)
- Owner: `USFS_RMRS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
