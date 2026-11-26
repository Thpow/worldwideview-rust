# NERR Boundaries

WorldWideView Rust data-source package for `arcgis.8aca6f37c0c5.l0`.

ArcGIS FeatureServer layer 'NERRBoundaries' from 'NERRBoundaries'. This data came from the NOAA NERRS Centralized Data Management Office - All NERRS Boundaries shapefile, except for two boundaries that I got updated directly from the Reserves: Connecticut – from their NERR research coordinator and Weeks Bay – from their NERR GIS specialist. This layer contains all NERRS boundaries, that were edited to just contain

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8aca6f37c0c543f78680ff43cf337ab6
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/NERRBoundaries/FeatureServer
- Layer: `NERRBoundaries` (`esriGeometryPolygon`)
- Owner: `elizabeth.pinnix_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
