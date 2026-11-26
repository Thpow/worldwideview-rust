# ID Ecoregion Provinces

WorldWideView Rust data-source package for `arcgis.20bfd5c6052a.l0`.

ArcGIS FeatureServer layer 'ID_EcoregionProvinces' from 'ID_EcoregionProvinces'. Dominant tree species by ecoregion province, Idaho, 2015. Derived from EVALIDator for the Rocky Mountain Research Station's Forest Inventory and Analysis Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=20bfd5c6052a474399bb5372ce9fbb85
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/ID_EcoregionProvinces/FeatureServer
- Layer: `ID_EcoregionProvinces` (`esriGeometryPolygon`)
- Owner: `USFS_RMRS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
