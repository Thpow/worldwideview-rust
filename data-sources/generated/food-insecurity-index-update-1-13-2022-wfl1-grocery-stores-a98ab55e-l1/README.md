# Grocery Stores

WorldWideView Rust data-source package for `arcgis.a98ab55e7d83.l1`.

ArcGIS FeatureServer layer 'Grocery Stores' from 'Food Insecurity Index Update 1_13_2022_WFL1'. Updated and simplified FII, Jan 2022

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a98ab55e7d834ae7b8d647385f835002
- Service: https://services1.arcgis.com/4pYHyjjOPNwIcnDB/arcgis/rest/services/Food_Insecurity_Index_Update_1_13_2022_WFL1/FeatureServer
- Layer: `Grocery Stores` (`esriGeometryPoint`)
- Owner: `fu_ghost`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
