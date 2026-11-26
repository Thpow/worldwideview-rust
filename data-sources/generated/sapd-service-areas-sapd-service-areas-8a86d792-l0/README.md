# SAPD Service Areas: SAPD_Service_Areas

WorldWideView Rust data-source package for `arcgis.8a86d7923b0b.l0`.

ArcGIS FeatureServer layer 'SAPD_Service_Areas' from 'SAPD Service Areas'. The SAPDServiceAreas dataset defines the Service Areas of the San Antonio Police Department.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a86d7923b0b45d7a3fe7e9268138d33
- Service: https://services.arcgis.com/g1fRTDLeMgspWrYp/arcgis/rest/services/SAPD_Service_Areas/FeatureServer
- Layer: `SAPD_Service_Areas` (`esriGeometryPolygon`)
- Owner: `CoSAGIS_Opendata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
