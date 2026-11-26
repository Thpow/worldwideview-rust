# Precinct Population : Precinct Population

WorldWideView Rust data-source package for `arcgis.9dbbf7a55cb7.l0`.

ArcGIS FeatureServer layer 'Precinct Population' from 'Precinct Population '. Crimes in NYC by precinct per 1000 residents.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9dbbf7a55cb746df911090222e833f00
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/Precinct_Population_/FeatureServer
- Layer: `Precinct Population` (`esriGeometryPolygon`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
