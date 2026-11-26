# CCC Food Insecurity View — CCC Food Insecurity

WorldWideView Rust data-source package for `arcgis.780ae09052ab.l0`.

ArcGIS FeatureServer layer 'CCC_FoodInsecurity' from 'CCC_FoodInsecurity_View'. Food insecurity in Contra Costa County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=780ae09052ab4700aa957594c8f8d14d
- Service: https://services3.arcgis.com/42Dx6OWonqK9LoEE/arcgis/rest/services/CCC_FoodInsecurity_View/FeatureServer
- Layer: `CCC_FoodInsecurity` (`esriGeometryPolygon`)
- Owner: `bhartley_doit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
