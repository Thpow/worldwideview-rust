# City Council District: CityCouncilDistrict

WorldWideView Rust data-source package for `arcgis.a04e36fabf2a.l0`.

ArcGIS FeatureServer layer 'CityCouncilDistrict' from 'City Council District'. These districts were created by the Department of City Planning to aid city agencies in administering public services.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a04e36fabf2a45c29737201151d00304
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/CityCouncilDistrict_view/FeatureServer
- Layer: `CityCouncilDistrict` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
