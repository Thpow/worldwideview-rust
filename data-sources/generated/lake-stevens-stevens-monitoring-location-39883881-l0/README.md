# Lake Stevens — Stevens Monitoring Location

WorldWideView Rust data-source package for `arcgis.39883881ca66.l0`.

ArcGIS FeatureServer layer 'Stevens Monitoring Location' from 'Lake Stevens'. This service tracks the lake boundary layer, Buoys, and Bathymetry.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=39883881ca664bc9b4205a934ffbc394
- Service: https://services.arcgis.com/gr7sYYW0YAciUIIG/arcgis/rest/services/Lake_Stevens/FeatureServer
- Layer: `Stevens Monitoring Location` (`esriGeometryPoint`)
- Owner: `zkathe@lakestevenswa.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
