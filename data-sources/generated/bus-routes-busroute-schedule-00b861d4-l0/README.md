# Bus Routes — BusRoute Schedule

WorldWideView Rust data-source package for `arcgis.00b861d4412c.l0`.

ArcGIS FeatureServer layer 'BusRoute_Schedule' from 'Bus Routes'. Individual line representation of LYNX local bus routes with service schedule attributes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00b861d4412c4bc48917cd72acedacad
- Service: https://services2.arcgis.com/rp0R3ANPwsAdELpS/arcgis/rest/services/BusRoute_Schedule/FeatureServer
- Layer: `BusRoute_Schedule` (`esriGeometryPolyline`)
- Owner: `LYNX_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
