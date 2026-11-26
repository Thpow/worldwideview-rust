# River Gauges

WorldWideView Rust data-source package for `arcgis.c31e84ede61e.l0`.

ArcGIS FeatureServer layer 'River_Gauges' from 'River Gauges'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c31e84ede61e44c4843fe7c7d62caf61
- Service: https://services1.arcgis.com/6oz1ALkDiRZ7VlIc/arcgis/rest/services/River_Gauges/FeatureServer
- Layer: `River_Gauges` (`esriGeometryPoint`)
- Owner: `mcoenen`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
