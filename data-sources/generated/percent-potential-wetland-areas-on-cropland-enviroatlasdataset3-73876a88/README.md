# Percent potential wetland areas on cropland — Enviro Atlas Dataset3

WorldWideView Rust data-source package for `arcgis.73876a8864ad.l1`.

ArcGIS FeatureServer layer 'EnviroAtlasDataset3' from 'Percent potential wetland areas on cropland'. This map estimates the percent of land within each subwatershed (12-digit HUC) that may be suitable to support a wetland habitat but was cropland in 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73876a8864ad4ab1a81ec14b6054def2
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Percent_potential_wetland_areas_on_cropland/FeatureServer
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
