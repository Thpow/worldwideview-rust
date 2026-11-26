# Communication — Cell Towers

WorldWideView Rust data-source package for `arcgis.b4e47c9e6b8f.l2`.

ArcGIS FeatureServer layer 'Cell Towers' from 'Communication'. This database of communication infrastructure was compiled to support BRADD's hazard mitigation planning effort. This dataset is still in development.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4e47c9e6b8f49189940661b4ccbe4e3
- Service: https://services6.arcgis.com/LledJs8ADlUCS7Cz/arcgis/rest/services/Communication/FeatureServer
- Layer: `Cell Towers` (`esriGeometryPoint`)
- Owner: `BRADD_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
