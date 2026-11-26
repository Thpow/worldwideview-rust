# Incidents dashboard — Points

WorldWideView Rust data-source package for `arcgis.0edd1400cb6b.l0`.

ArcGIS FeatureServer layer 'Points' from 'Incidents_dashboard'. A feature layer view used to monitor emergency incident locations and related information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0edd1400cb6b402da24390883b23306e
- Service: https://services2.arcgis.com/Rj8QhN9Wb2hxHgpN/arcgis/rest/services/Incidents_dashboard_913eb0fb75d849f5aceff5fe6ffcf4bd/FeatureServer
- Layer: `Points` (`esriGeometryPoint`)
- Owner: `ericqueller`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
