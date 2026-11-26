# Percent potential wetland areas — Enviro Atlas Dataset3

WorldWideView Rust data-source package for `arcgis.208239aaf874.l1`.

ArcGIS FeatureServer layer 'EnviroAtlasDataset3' from 'Percent potential wetland areas'. This map estimates the percent of land within each subwatershed (12-digit HUC) that may be suitable to support a wetland habitat for 2016-2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=208239aaf8744d5fbc4d730aafe86c89
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Percent_potential_wetland_areas/FeatureServer
- Layer: `EnviroAtlasDataset3` (`esriGeometryPolygon`)
- Owner: `enviroatlas_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
