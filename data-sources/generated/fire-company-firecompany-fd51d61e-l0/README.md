# Fire Company: FireCompany

WorldWideView Rust data-source package for `arcgis.fd51d61e2958.l0`.

ArcGIS FeatureServer layer 'FireCompany' from 'Fire Company'. The service area boundaries for New York City's fire companies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd51d61e29584bc2830e1bb4242e7a99
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/FireCompany_view/FeatureServer
- Layer: `FireCompany` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
