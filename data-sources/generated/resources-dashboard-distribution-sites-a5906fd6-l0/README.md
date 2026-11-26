# Resources dashboard — Distribution Sites

WorldWideView Rust data-source package for `arcgis.a5906fd6b2c5.l0`.

ArcGIS FeatureServer layer 'Distribution Sites' from 'Resources_dashboard'. A feature layer view used to monitor emergency resources such as shelters and distribution points for essential items and care.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5906fd6b2c5485a95b0cf8149e70ae3
- Service: https://services2.arcgis.com/Rj8QhN9Wb2hxHgpN/arcgis/rest/services/Resources_dashboard_913eb0fb75d849f5aceff5fe6ffcf4bd/FeatureServer
- Layer: `Distribution Sites` (`esriGeometryPoint`)
- Owner: `ericqueller`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
