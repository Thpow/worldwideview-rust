# Testing Locations public — Testing Locations (nicole.ceranek@mctx.org MOCO)

WorldWideView Rust data-source package for `arcgis.d7a690290a8a.l0`.

ArcGIS FeatureServer layer 'Testing Locations' from 'TestingLocations_public'. A feature layer view used by the public to view information about COVID-19 testing locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d7a690290a8a4d7682297d9708873d16
- Service: https://services1.arcgis.com/PRoAPGnMSUqvTrzq/arcgis/rest/services/TestingLocations_public/FeatureServer
- Layer: `Testing Locations` (`esriGeometryPoint`)
- Owner: `nicole.ceranek@mctx.org_MOCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
