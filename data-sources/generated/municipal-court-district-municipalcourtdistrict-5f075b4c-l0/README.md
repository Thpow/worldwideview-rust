# Municipal Court District: MunicipalCourtDistrict

WorldWideView Rust data-source package for `arcgis.5f075b4cbe1a.l0`.

ArcGIS FeatureServer layer 'MunicipalCourtDistrict' from 'Municipal Court District'. The New York City Municipal Court boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f075b4cbe1a4938aeab0d28f0a75b6f
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/MunicipalCourtDistrict_view/FeatureServer
- Layer: `MunicipalCourtDistrict` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
