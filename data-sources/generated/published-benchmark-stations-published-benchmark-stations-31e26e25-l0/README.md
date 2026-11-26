# Published Benchmark Stations

WorldWideView Rust data-source package for `arcgis.31e26e25951d.l0`.

ArcGIS FeatureServer layer 'Published_Benchmark_Stations' from 'Published Benchmark Stations'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the National Oceanic and Atmospheric Administration, displays the Center for Operational Oceanographic Products and Services (CO-OPS) locations of all water level stations, in the United States and elsewhere, that have published bench mark sheets. This layer is checked we

- ArcGIS item: https://www.arcgis.com/home/item.html?id=31e26e25951d4a9cb6d650327fd44334
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/COOPS_Published_Benchmark_Stations_v1/FeatureServer
- Layer: `Published_Benchmark_Stations` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
