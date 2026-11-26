# Nrsfia Land Use Change 2019 — Landuse T1

WorldWideView Rust data-source package for `arcgis.a4182e6e6e08.l0`.

ArcGIS FeatureServer layer 'LANDUSE_T1' from 'NRSFIA_LandUseChange_2019'. This point feature class of land use change NRS region-wide for 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4182e6e6e084bdcae040ab5a328c1b3
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/NRS_LandUseChange_2019/FeatureServer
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
