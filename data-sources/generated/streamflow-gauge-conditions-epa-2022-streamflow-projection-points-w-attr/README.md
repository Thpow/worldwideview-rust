# Streamflow Gauge Conditions (EPA 2022)

WorldWideView Rust data-source package for `arcgis.f2734a24e9c6.l0`.

ArcGIS FeatureServer layer 'streamflow_projection_points_w_attributes_2020_01_02' from 'Streamflow Gauge Conditions (EPA 2022)'. This content item depicts streamflow gauge conditions across the United States. These data support the Creating Resilient Water Utilities Streamflow Projections Map, which provides projections of changes in streamflow through U.S. streams and rivers under multiple scenarios of changes in temperature and precipitation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2734a24e9c64caf967b4bf4a1aab44c
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/CREAT_Streamflow_points_grid/FeatureServer
- Layer: `streamflow_projection_points_w_attributes_2020_01_02` (`esriGeometryPoint`)
- Owner: `ggray_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
