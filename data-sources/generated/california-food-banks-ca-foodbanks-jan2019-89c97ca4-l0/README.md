# California Food Banks — CA Foodbanks Jan2019

WorldWideView Rust data-source package for `arcgis.89c97ca4f4f3.l0`.

ArcGIS FeatureServer layer 'CA_Foodbanks_Jan2019' from 'California Food Banks'. California Food Banks as compiled by the California Governor’s Office of Emergency Services.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=89c97ca4f4f34ec1827b1fa6c1700c51
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/Food_Banks/FeatureServer
- Layer: `CA_Foodbanks_Jan2019` (`esriGeometryPoint`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
