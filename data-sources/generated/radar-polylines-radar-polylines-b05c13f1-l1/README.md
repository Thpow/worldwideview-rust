# RADAR Polylines

WorldWideView Rust data-source package for `arcgis.b05c13f1f0db.l1`.

ArcGIS FeatureServer layer 'RADAR_Polylines' from 'RADAR_Polylines'. Radar track showing aircraft deviation from flight-planned route.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b05c13f1f0db4c41b7b0e218ce28a6df
- Service: https://services1.arcgis.com/wfNKYeHsOyaFyPw3/arcgis/rest/services/RADAR_Polylines/FeatureServer
- Layer: `RADAR_Polylines` (`esriGeometryPolyline`)
- Owner: `geoscienceaustralia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
