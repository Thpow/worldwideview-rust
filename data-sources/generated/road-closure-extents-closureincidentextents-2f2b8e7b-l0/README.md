# Road Closure Extents — Closure Incident Extents

WorldWideView Rust data-source package for `arcgis.2f2b8e7babb6.l0`.

ArcGIS FeatureServer layer 'ClosureIncidentExtents' from 'Road Closure Extents'. IDOT makes it a priority to consistently update our motorists on planned lane changes or closures due to road construction projects and other planned and unplanned events.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f2b8e7babb64a3f8280b6d43d8ad824
- Service: https://services2.arcgis.com/aIrBD8yn1TDTEXoz/arcgis/rest/services/ClosureIncidentExtents/FeatureServer
- Layer: `ClosureIncidentExtents` (`esriGeometryPolyline`)
- Owner: `IDOTAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
