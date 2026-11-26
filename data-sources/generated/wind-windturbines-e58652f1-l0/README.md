# wind — windturbines

WorldWideView Rust data-source package for `arcgis.e58652f1253b.l0`.

ArcGIS FeatureServer layer 'windturbines' from 'wind'. Imperial County wind farm

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e58652f1253b4a35889b105f8cc28baf
- Service: https://services1.arcgis.com/fwUrSNrE506Uxp7v/arcgis/rest/services/wind/FeatureServer
- Layer: `windturbines` (`esriGeometryMultipoint`)
- Owner: `Derek_Newland_ICPDS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
