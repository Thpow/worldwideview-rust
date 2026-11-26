# Storymap Data — Amazon Inventory

WorldWideView Rust data-source package for `arcgis.bb2ad84dfaa6.l0`.

ArcGIS FeatureServer layer 'Amazon_Inventory' from 'Storymap_Data_gdb'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb2ad84dfaa647c6863ad61203477292
- Service: https://services1.arcgis.com/1AlElnGrgBM62OSj/arcgis/rest/services/Storymap_Data_gdb/FeatureServer
- Layer: `Amazon_Inventory` (`esriGeometryPoint`)
- Owner: `grock_ohiodot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
