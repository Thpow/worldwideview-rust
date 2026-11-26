# NYPD Precinct: NYPDPrecinct

WorldWideView Rust data-source package for `arcgis.85f4857029eb.l0`.

ArcGIS FeatureServer layer 'NYPDPrecinct' from 'NYPD Precinct'. The service area boundaries for New York City's police precincts. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85f4857029eb44258424eb9f2efc853f
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/NYPDPrecinct_view/FeatureServer
- Layer: `NYPDPrecinct` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
