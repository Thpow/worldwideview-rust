# Tide Stations Interpolation — Tide Stations

WorldWideView Rust data-source package for `arcgis.2f0f24f3e605.l0`.

ArcGIS FeatureServer layer 'Tide Stations' from 'Tide Stations Interpolation Feature Layer'. This feature layer is for the Tide Stations Interpolation data source for the LABINS website. The data source is pg11-1, and the feature class is base_and_survey.sde.tide_stations_3857 and base_and_survey.sde.tide_interpolation_3857.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f0f24f3e60541d4b57a78a5450b1d1b
- Service: https://services7.arcgis.com/5MoZ4rGFfgp2h955/arcgis/rest/services/Tide_Stations_Interpolation_Feature_Layer/FeatureServer
- Layer: `Tide Stations` (`esriGeometryPoint`)
- Owner: `mcore_FREAC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
