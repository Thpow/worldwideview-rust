# MDC District Plan Transmission Lines

WorldWideView Rust data-source package for `arcgis.abffeceb99dc.l5`.

ArcGIS FeatureServer layer 'Transmission Lines' from 'MDC District Plan Transmission Lines'. Line feature class containing transmission lines included in the Manawatū District Councils current District Plan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=abffeceb99dc484fb33504f5eac712ab
- Service: https://services9.arcgis.com/CzWZ8m5FuciqBibe/arcgis/rest/services/Transmission_Lines/FeatureServer
- Layer: `Transmission Lines` (`esriGeometryPolyline`)
- Owner: `GIS.MDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
