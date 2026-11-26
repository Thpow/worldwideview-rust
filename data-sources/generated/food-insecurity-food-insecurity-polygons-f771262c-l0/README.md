# Food Insecurity — Food Insecurity Polygons

WorldWideView Rust data-source package for `arcgis.f771262c248e.l0`.

ArcGIS FeatureServer layer 'Food Insecurity Polygons' from 'Food Insecurity'. Food insecurity estimated calculations by Feeding America based on Arlington County census tracts and American Community Survey (ACS) data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f771262c248e47b2aad8322d6a1a4030
- Service: https://services1.arcgis.com/JrtUzVcH8S2wnzVH/arcgis/rest/services/od_Food_Insecurity/FeatureServer
- Layer: `Food Insecurity Polygons` (`esriGeometryPolygon`)
- Owner: `arlgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
