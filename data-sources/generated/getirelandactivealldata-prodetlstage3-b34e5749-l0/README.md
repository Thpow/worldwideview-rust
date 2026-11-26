# Get Ireland Active All Data — Prod ETL Stage3

WorldWideView Rust data-source package for `arcgis.b34e5749ebff.l0`.

ArcGIS FeatureServer layer 'ProdETLStage3' from 'GetIrelandActiveAllData'. A point feature layer containing opportunities to be active in Ireland, including trails, clubs, activity locations and facilities, compiled and maintained by Sport Ireland

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b34e5749ebff4ee3bd2a6cafd9af39c2
- Service: https://services-eu1.arcgis.com/CltcWyRoZmdwaB7T/arcgis/rest/services/GetIrelandActiveAllData/FeatureServer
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
