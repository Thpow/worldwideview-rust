# Boat Launch Sites — All Access Sites

WorldWideView Rust data-source package for `arcgis.b3ab0451494c.l0`.

ArcGIS FeatureServer layer 'AllAccessSites' from 'Boat Launch Sites'. Comprehensive map of Tennessee boat ramps and related access facilities including amenities and site management details to support boating and fishing activities statewide.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3ab0451494c4d2aaea1c656eed8d2a0
- Service: https://services3.arcgis.com/PWXNAH2YKmZY7lBq/arcgis/rest/services/Boat_Launch_Sites/FeatureServer
- Layer: `AllAccessSites` (`esriGeometryPoint`)
- Owner: `TWRA_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
