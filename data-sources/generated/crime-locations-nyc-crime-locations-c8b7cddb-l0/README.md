# Crime Locations: NYC Crime Locations

WorldWideView Rust data-source package for `arcgis.c8b7cddb041b.l0`.

ArcGIS FeatureServer layer 'NYC Crime Locations' from 'Crime Locations'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8b7cddb041b4db99d7e39a8ac64b812
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/NYC_Crime_Locations_PROD_view/FeatureServer
- Layer: `NYC Crime Locations` (`esriGeometryPoint`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
