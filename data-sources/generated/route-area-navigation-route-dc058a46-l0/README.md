# Area navigation route

WorldWideView Rust data-source package for `arcgis.dc058a463e96.l0`.

ArcGIS FeatureServer layer 'Area navigation route' from 'Route'. Routes within the Dutch FIR.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dc058a463e9642648f266e95b18b3dff
- Service: https://services-eu1.arcgis.com/OtUwzhpKSdeXgRIB/arcgis/rest/services/Routes_data/FeatureServer
- Layer: `Area navigation route` (`esriGeometryPolyline`)
- Owner: `LVNL_algemeen`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
