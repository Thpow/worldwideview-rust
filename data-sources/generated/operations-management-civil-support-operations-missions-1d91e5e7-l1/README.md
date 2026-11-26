# Operations Management - Civil Support — operations missions

WorldWideView Rust data-source package for `arcgis.1d91e5e720e6.l1`.

ArcGIS FeatureServer layer 'operations_missions' from 'Operations Management - Civil Support'. This is the main dataset containing all layers necessary to operate applications within the solution.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1d91e5e720e649a2bdfc0f2ee2360bdd
- Service: https://services5.arcgis.com/HdEwJE6t7mCQx6E5/arcgis/rest/services/service_27c1158432494c70944bb062ed453856/FeatureServer
- Layer: `operations_missions` (`esriGeometryPoint`)
- Owner: `barmstrong_defense`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
