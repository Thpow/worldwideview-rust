# NRS Land Use Change 2018 — Landuse T1

WorldWideView Rust data-source package for `arcgis.895d4095e436.l0`.

ArcGIS FeatureServer layer 'LANDUSE_T1' from 'NRS_LandUseChange_2018'. Data produced by Mark Nelson to make 2013 and 2018 land use maps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=895d4095e436494bb9d44abda950b485
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/NRS_LandUseChange/FeatureServer
- Layer: `LANDUSE_T1` (`esriGeometryPoint`)
- Owner: `USFS_NRS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
