# Livestock Sheeps Feature Class

WorldWideView Rust data-source package for `arcgis.faab95be3373.l1`.

ArcGIS FeatureServer layer 'LivestockSheeps_FeatureClass' from 'Total Sheep from 2004 to 2022'. Ontario Livestock Statistical Data - Number of Sheep 2022 (February 2023)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=faab95be33734cc7b10b09fb87bcb111
- Service: https://services1.arcgis.com/pbmLC0kii9WWwA29/arcgis/rest/services/Total_Sheep_from_2004_to_2022/FeatureServer
- Layer: `LivestockSheeps_FeatureClass` (`esriGeometryPolygon`)
- Owner: `OMAFRAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
