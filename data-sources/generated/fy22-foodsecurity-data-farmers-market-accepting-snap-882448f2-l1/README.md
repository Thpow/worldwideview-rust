# FY22 Food Security Data — Farmers Market Accepting SNAP

WorldWideView Rust data-source package for `arcgis.882448f2f3da.l1`.

ArcGIS FeatureServer layer 'Farmers Market Accepting SNAP' from 'FY22_FoodSecurity_Data'. Contains the food distribution, food insecurity, and census data for the George Washington Planning District. FY22

- ArcGIS item: https://www.arcgis.com/home/item.html?id=882448f2f3da40138c96742ce1ce30a8
- Service: https://services7.arcgis.com/mD6jOwyMLVCzQZ4T/arcgis/rest/services/FY22_FoodSecurity_Data/FeatureServer
- Layer: `Farmers Market Accepting SNAP` (`esriGeometryPoint`)
- Owner: `dmaher@fredfood.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
