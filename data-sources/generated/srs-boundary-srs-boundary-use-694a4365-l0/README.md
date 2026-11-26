# SRS boundary — SRS boundary USE

WorldWideView Rust data-source package for `arcgis.694a436513ae.l0`.

ArcGIS FeatureServer layer 'SRS_boundary_USE' from 'SRS boundary'. Modified for the Southern Forest Futures Project

- ArcGIS item: https://www.arcgis.com/home/item.html?id=694a436513ae412d941416b312d18d57
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/SRS_boundary_USE/FeatureServer
- Layer: `SRS_boundary_USE` (`esriGeometryPolygon`)
- Owner: `USFS_SouthernResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
