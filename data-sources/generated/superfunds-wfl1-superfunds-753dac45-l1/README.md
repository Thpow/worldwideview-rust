# superfunds

WorldWideView Rust data-source package for `arcgis.753dac45b883.l1`.

ArcGIS FeatureServer layer 'Superfunds' from 'superfunds_WFL1'. superfund minority buffer

- ArcGIS item: https://www.arcgis.com/home/item.html?id=753dac45b88349258230f8bbff17f62e
- Service: https://services.arcgis.com/ycIuRaoIC4UuCDAS/arcgis/rest/services/superfunds_WFL1/FeatureServer
- Layer: `Superfunds` (`esriGeometryPoint`)
- Owner: `HawRiver_UNC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
