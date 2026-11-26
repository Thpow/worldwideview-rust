# Testing Locations public — Testing Locations

WorldWideView Rust data-source package for `arcgis.502998003e26.l0`.

ArcGIS FeatureServer layer 'Testing Locations' from 'TestingLocations_public'. A feature layer view used by the public to view information about COVID-19 testing locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=502998003e264a7bad99c7d4144df88d
- Service: https://services3.arcgis.com/FvqmbdgeOdN6wKrI/arcgis/rest/services/TestingLocations_public/FeatureServer
- Layer: `Testing Locations` (`esriGeometryPoint`)
- Owner: `pittsfieldgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
