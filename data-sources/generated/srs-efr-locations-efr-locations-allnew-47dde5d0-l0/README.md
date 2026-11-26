# SRS EFR locations — EFR locations Allnew

WorldWideView Rust data-source package for `arcgis.47dde5d04b57.l0`.

ArcGIS FeatureServer layer 'EFR_locations_ALLNEW' from 'SRS EFR locations'. Feature layer containing point locations of Southern Research Station EFR forests.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47dde5d04b57427c9c26d25bb1f6e666
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/EFR_locations_ALLNEW/FeatureServer
- Layer: `EFR_locations_ALLNEW` (`esriGeometryPoint`)
- Owner: `USFS_SouthernResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
