# Community District: CommunityDistrict

WorldWideView Rust data-source package for `arcgis.14ddadac3208.l0`.

ArcGIS FeatureServer layer 'CommunityDistrict' from 'Community District'. These districts were created by the Department of City Planning to aid city agencies in administering public services.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=14ddadac32084376af9bed3312166f57
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/CommunityDistrict_view/FeatureServer
- Layer: `CommunityDistrict` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
