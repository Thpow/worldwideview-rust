# Percent cropland — EnviroAtlas Dataset1

WorldWideView Rust data-source package for `arcgis.94778b8e4e05.l1`.

ArcGIS FeatureServer layer 'EnviroAtlas_Dataset1' from 'Percent cropland'. This EnviroAtlas feature service includes layers depicting EnviroAtlas national metrics mapped at the 12-digit HUC within the conterminous United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=94778b8e4e054ad099a60280c66866c5
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Percent_cropland/FeatureServer
- Layer: `EnviroAtlas_Dataset1` (`esriGeometryPolygon`)
- Owner: `enviroatlas_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
