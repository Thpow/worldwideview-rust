# Water Rights — Point of Diversion

WorldWideView Rust data-source package for `arcgis.8c2e020d9608.l76`.

ArcGIS FeatureServer layer 'Point of Diversion' from 'Water Rights'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c2e020d96084ff4aae56842a771bb00
- Service: https://services8.arcgis.com/BC17fq5IVS1jdXz4/arcgis/rest/services/Water_Rights/FeatureServer
- Layer: `Point of Diversion` (`esriGeometryPoint`)
- Owner: `dgrber`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
