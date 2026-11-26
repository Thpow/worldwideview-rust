# Snow Routes Public View — SnowRoutes

WorldWideView Rust data-source package for `arcgis.03499fdbfa2a.l0`.

ArcGIS FeatureServer layer 'SnowRoutes' from 'Snow_Routes_Public_View'. A feature layer used to store and display snow route information and route status updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03499fdbfa2a4e40880f34825b0efc8c
- Service: https://services6.arcgis.com/bdPqSfflsdgFRVVM/arcgis/rest/services/Snow_Routes_Public_View/FeatureServer
- Layer: `SnowRoutes` (`esriGeometryPolyline`)
- Owner: `snowops_syr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
