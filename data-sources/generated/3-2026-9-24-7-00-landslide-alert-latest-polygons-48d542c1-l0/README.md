# Landslide Alert latest polygons

WorldWideView Rust data-source package for `arcgis.48d542c19bfe.l0`.

ArcGIS FeatureServer layer 'Landslide_Alert_latest_polygons' from '大雨警報(浸水害 )・洪水警報危険度分布（統合版）(過去3日間) (気象庁, 2026/9/24 7:00時点)'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48d542c19bfe46f4b794780ade5b7047
- Service: https://services.arcgis.com/VZFBz62gxB8VrbIS/arcgis/rest/services/Landslide_Alert_latest_f3478/FeatureServer
- Layer: `Landslide_Alert_latest_polygons` (`esriGeometryPolygon`)
- Owner: `NIED_CRS@bosai`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
