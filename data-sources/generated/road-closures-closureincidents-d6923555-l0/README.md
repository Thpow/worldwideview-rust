# Road Closures — Closure Incidents

WorldWideView Rust data-source package for `arcgis.d692355520e9.l0`.

ArcGIS FeatureServer layer 'ClosureIncidents' from 'Road Closures'. IDOT makes it a priority to consistently update our motorists on planned lane changes or closures due to road construction projects and other planned and unplanned events.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d692355520e94d39a028f79248b75ef7
- Service: https://services2.arcgis.com/aIrBD8yn1TDTEXoz/arcgis/rest/services/ClosureIncidents/FeatureServer
- Layer: `ClosureIncidents` (`esriGeometryPoint`)
- Owner: `IDOTAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
