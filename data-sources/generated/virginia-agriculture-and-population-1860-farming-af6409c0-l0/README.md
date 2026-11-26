# Virginia Agriculture and Population 1860 — farming

WorldWideView Rust data-source package for `arcgis.af6409c05967.l0`.

ArcGIS FeatureServer layer 'farming' from 'Virginia Agriculture and Population 1860'. Historical agricultural and demographic data for Virginia in 1860, including farm production, livestock, population, and related county-level indicators.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=af6409c05967463b8d7affbf5b672559
- Service: https://services1.arcgis.com/TQSFiGYN0xveoERF/arcgis/rest/services/virginiacropspops1860/FeatureServer
- Layer: `farming` (`esriGeometryPolygon`)
- Owner: `vgagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
