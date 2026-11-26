# NM Ecoregion Province — NM Eco Map Provinces

WorldWideView Rust data-source package for `arcgis.27086cf70b21.l0`.

ArcGIS FeatureServer layer 'NM_EcoMapProvinces' from 'NM_Ecoregion_Province '. Dominant tree species by ecoregion province, New Mexico, 2015. Derived from EVALIDator for the Rocky Mountain Research Station's Forest Inventory and Analysis Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27086cf70b2141ecbe827a1b32da1916
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/IW_Tree_Species_Biomass_Ecomap_Province_update/FeatureServer
- Layer: `NM_EcoMapProvinces` (`esriGeometryPolygon`)
- Owner: `USFS_RMRS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
