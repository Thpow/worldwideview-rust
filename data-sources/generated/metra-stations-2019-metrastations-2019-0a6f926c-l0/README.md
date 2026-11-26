# Metra Stations (2019): MetraStations_2019

WorldWideView Rust data-source package for `arcgis.0a6f926c43f4.l0`.

ArcGIS FeatureServer layer 'MetraStations_2019' from 'Metra Stations (2019)'. Feature class represents all Metra stations, with weekday ridership data (2018) and parking capacity (2019) and utilization (2017). Added GTFS_stop_id, station_short_name and community_relations_staff on Feb 2021

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a6f926c43f44348a34faba5cc403059
- Service: https://services3.arcgis.com/6LvtIYUSMXW8Tb6o/arcgis/rest/services/metra_stations_2018/FeatureServer
- Layer: `MetraStations_2019` (`esriGeometryPoint`)
- Owner: `esalas_metra`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
