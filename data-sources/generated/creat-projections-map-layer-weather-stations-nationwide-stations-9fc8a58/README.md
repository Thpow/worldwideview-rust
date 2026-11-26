# CREAT Projections Map Layer — Nationwide Stations

WorldWideView Rust data-source package for `arcgis.9fc8a585f9e3.l0`.

ArcGIS FeatureServer layer 'Nationwide Stations' from 'CREAT Projections Map Layer: Weather_Stations'. This station points layer is part of the CREAT Climate Scenarios Projection Map application. This layer contains locations of weather monitoring stations, and records of past and project future number of Extreme Heat days (days over 100 °F). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9fc8a585f9e34e1da4fda90edec0797f
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Weather_Stations/FeatureServer
- Layer: `Nationwide Stations` (`esriGeometryPoint`)
- Owner: `ggray_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
