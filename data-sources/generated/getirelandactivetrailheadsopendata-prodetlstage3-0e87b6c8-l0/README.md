# Get Ireland Active Trail Heads Open Data — Prod ETL Stage3

WorldWideView Rust data-source package for `arcgis.0e87b6c84351.l0`.

ArcGIS FeatureServer layer 'ProdETLStage3' from 'GetIrelandActiveTrailHeadsOpenData'. A point feature layer containing the trailheads within the National Trails Register for Ireland, compiled and maintained by Sport Ireland

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0e87b6c843514b43afa14fe413be6d6f
- Service: https://services-eu1.arcgis.com/CltcWyRoZmdwaB7T/arcgis/rest/services/GetIrelandActiveTrailHeads/FeatureServer
- Layer: `ProdETLStage3` (`esriGeometryPoint`)
- Owner: `admin_getirelandactive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
