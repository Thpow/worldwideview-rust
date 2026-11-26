# Oceanographic Observation Benchmarks

WorldWideView Rust data-source package for `arcgis.9c3148881b8a.l0`.

ArcGIS FeatureServer layer 'Benchmarks' from 'Oceanographic Observation Benchmarks'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the National Oceanic and Atmospheric Administration, displays the Center for Operational Oceanographic Products and Services (CO-OPS) locations of present and historical stations in the United States at which benchmarks have been derived from oceanographic observations. T

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c3148881b8a419c8960280cbb136a41
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/COOPS_Benchmarks_v1/FeatureServer
- Layer: `Benchmarks` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
