# Cell Towers (bladds demo)

WorldWideView Rust data-source package for `arcgis.40fb8f954f1d.l0`.

ArcGIS FeatureServer layer 'CellTowers' from 'Cell Towers'. Cell Towers Ottawa

- ArcGIS item: https://www.arcgis.com/home/item.html?id=40fb8f954f1d411f82f4acbd5b3f945d
- Service: https://services9.arcgis.com/NpwFUWAmNhyx31by/arcgis/rest/services/Cell_Towers/FeatureServer
- Layer: `CellTowers` (`esriGeometryPoint`)
- Owner: `bladds_demo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
