# BisonPoints

WorldWideView Rust data-source package for `arcgis.5c8e0022a311.l0`.

ArcGIS FeatureServer layer 'BisonPoints' from 'RDS_2021_0055: Primeval paths: Bison in West Virginia'. Historic bison trails and points in West Virginia

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c8e0022a3114e03b123525973eaf173
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/RDS_2021_0055/FeatureServer
- Layer: `BisonPoints` (`esriGeometryPoint`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
