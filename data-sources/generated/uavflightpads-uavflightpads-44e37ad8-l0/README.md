# UAV Flight Pads

WorldWideView Rust data-source package for `arcgis.44e37ad8c3ec.l0`.

ArcGIS FeatureServer layer 'UAVFlightPads' from 'UAVFlightPads'. City of Pendleton UAV Flight Pads.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44e37ad8c3ec4bc39793fea006eabc79
- Service: https://services3.arcgis.com/pi8Rll0S1Iwgkq8o/arcgis/rest/services/UAVFlightPads/FeatureServer
- Layer: `UAVFlightPads` (`esriGeometryPolygon`)
- Owner: `Pendleton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
