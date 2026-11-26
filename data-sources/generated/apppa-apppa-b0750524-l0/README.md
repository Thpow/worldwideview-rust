# APPPA

WorldWideView Rust data-source package for `arcgis.b0750524c79d.l0`.

ArcGIS FeatureServer layer 'APPPA' from 'APPPA'. Show the areas that fall under the jurisdiction of the Aircraft Pilot and Passenger Protection Act (APPPA).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b0750524c79d42aabd66aafe8827f592
- Service: https://services.arcgis.com/rt1leD4Hj3sLGHNL/arcgis/rest/services/APPPA/FeatureServer
- Layer: `APPPA` (`esriGeometryPolygon`)
- Owner: `GIS_normanok`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
