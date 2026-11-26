# Federal Navigation Channel

WorldWideView Rust data-source package for `arcgis.f983e4706141.l0`.

ArcGIS FeatureServer layer 'Federal_Navigation_Channel' from 'DCM Federal Navigation Channel - 20150604'. Federal Navigation Channels in North Carolina.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f983e4706141417b8029e2ac29e82763
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/Federal_Navigation_Channel/FeatureServer
- Layer: `Federal_Navigation_Channel` (`esriGeometryPolygon`)
- Owner: `krrichardson_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
