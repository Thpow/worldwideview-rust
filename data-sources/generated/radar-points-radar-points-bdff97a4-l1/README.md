# RADAR Points

WorldWideView Rust data-source package for `arcgis.bdff97a46223.l1`.

ArcGIS FeatureServer layer 'RADAR_Points' from 'RADAR_Points'. Radar signal positions showing aircraft deviation from flight-planned route.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bdff97a46223425699830efb54200100
- Service: https://services1.arcgis.com/wfNKYeHsOyaFyPw3/arcgis/rest/services/RADAR_Points/FeatureServer
- Layer: `RADAR_Points` (`esriGeometryPoint`)
- Owner: `geoscienceaustralia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
