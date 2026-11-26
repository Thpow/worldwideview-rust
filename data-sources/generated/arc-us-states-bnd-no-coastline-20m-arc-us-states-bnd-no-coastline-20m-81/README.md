# arc_us_states_bnd_no_coastline_20m: arc_us_states_bnd_no_coastline_20m

WorldWideView Rust data-source package for `arcgis.8186d6474a00.l0`.

ArcGIS FeatureServer layer 'arc_us_states_bnd_no_coastline_20m' from 'arc_us_states_bnd_no_coastline_20m'. This layer of U.S. states without coastlines provides a reference and context for other map features. It was derived from U.S. Census Bureau's 1:20,000,000 Cartographic Boundary Files from 2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8186d6474a00434187be41b170305370
- Service: https://services.arcgis.com/nkunl3y8FDxPkXDl/arcgis/rest/services/arc_us_states_bnd_no_coastline_20m/FeatureServer
- Layer: `arc_us_states_bnd_no_coastline_20m` (`esriGeometryPolyline`)
- Owner: `kwitt_arcgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
