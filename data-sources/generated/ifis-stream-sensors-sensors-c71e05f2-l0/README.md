# IFIS Stream Sensors

WorldWideView Rust data-source package for `arcgis.c71e05f2a795.l0`.

ArcGIS FeatureServer layer 'Sensors' from 'IFIS Stream Sensors'. IFC Stream Sensors

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c71e05f2a79548a5aa781a6a009ff781
- Service: https://services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/IFIS_River_Sensors_View/FeatureServer
- Layer: `Sensors` (`esriGeometryPoint`)
- Owner: `IowaDOT_SODA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
