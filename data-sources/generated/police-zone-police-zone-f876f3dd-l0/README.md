# Police Zone: Police Zone

WorldWideView Rust data-source package for `arcgis.f876f3dde603.l0`.

ArcGIS FeatureServer layer 'Police Zone' from 'Police Zone'. Zones are smaller sub areas located within Police Districts. Zones are then broken down into geocode areas. Zones may be used for crime analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f876f3dde6034d0ba6c655ab8336f55f
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Police_Zone/FeatureServer
- Layer: `Police Zone` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
