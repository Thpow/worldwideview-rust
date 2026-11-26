# Metra Stations 2017: MetraStations_2017

WorldWideView Rust data-source package for `arcgis.da600e831c3a.l0`.

ArcGIS FeatureServer layer 'MetraStations_2017' from 'Metra Stations 2017'. Feature class represents all Metra stations, with weekday ridership data (2016) and parking capacity and utilization (2017). Incl. Romeoville Station, opened 2/2018. Layer can and should be used for planning purposes as well as for mapping products.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=da600e831c3a484fa75195fa279545f1
- Service: https://services3.arcgis.com/6LvtIYUSMXW8Tb6o/arcgis/rest/services/MetraStations2017new/FeatureServer
- Layer: `MetraStations_2017` (`esriGeometryPoint`)
- Owner: `esalas_metra`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
