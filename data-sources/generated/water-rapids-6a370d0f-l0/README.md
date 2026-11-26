# Water — Rapids

WorldWideView Rust data-source package for `arcgis.6a370d0f4161.l0`.

ArcGIS FeatureServer layer 'Rapids' from 'Water'. Service for water related data layers in Clear Creek County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a370d0f416146a2bd16be4b1285d78c
- Service: https://services1.arcgis.com/faTiISwEuJk1lvB1/arcgis/rest/services/Water/FeatureServer
- Layer: `Rapids` (`esriGeometryPoint`)
- Owner: `cccmap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
