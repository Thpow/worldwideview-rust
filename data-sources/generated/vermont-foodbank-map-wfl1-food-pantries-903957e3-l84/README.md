# Vermont Foodbank Map — Food Pantries

WorldWideView Rust data-source package for `arcgis.903957e3c477.l84`.

ArcGIS FeatureServer layer 'Food Pantries' from 'Vermont Foodbank Map_WFL1'. Map of Vermont Foodbank service, food programs, food retailers, and select demographics in Vermont.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=903957e3c4774d228835e886ffc7fa3a
- Service: https://services1.arcgis.com/YiULsZbgRKmBtdZN/arcgis/rest/services/Vermont_Foodbank_Map_WFL1/FeatureServer
- Layer: `Food Pantries` (`esriGeometryPoint`)
- Owner: `amccar12@uvm.edu_UVM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
