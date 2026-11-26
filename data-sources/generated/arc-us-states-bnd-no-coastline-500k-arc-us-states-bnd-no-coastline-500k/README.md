# arc_us_states_bnd_no_coastline_500k: arc_us_states_bnd_no_coastline_500k

WorldWideView Rust data-source package for `arcgis.378e45e8a210.l0`.

ArcGIS FeatureServer layer 'arc_us_states_bnd_no_coastline_500k' from 'arc_us_states_bnd_no_coastline_500k'. This layer of U.S. states without coastlines provides a reference and context for other map features. It was derived from U.S. Census Bureau's 1:500,000 Cartographic Boundary Files from 2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=378e45e8a21041449cc6c00395374d4f
- Service: https://services.arcgis.com/nkunl3y8FDxPkXDl/arcgis/rest/services/arc_us_states_bnd_no_coastline_500k/FeatureServer
- Layer: `arc_us_states_bnd_no_coastline_500k` (`esriGeometryPolyline`)
- Owner: `kwitt_arcgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
