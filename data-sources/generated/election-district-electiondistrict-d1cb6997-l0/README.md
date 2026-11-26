# Election District: ElectionDistrict

WorldWideView Rust data-source package for `arcgis.d1cb699787af.l0`.

ArcGIS FeatureServer layer 'ElectionDistrict' from 'Election District'. These districts were created by the Department of City Planning to aid city agencies in administering public services.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d1cb699787af4e7791590d356721411e
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/ElectionDistrict_view/FeatureServer
- Layer: `ElectionDistrict` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
