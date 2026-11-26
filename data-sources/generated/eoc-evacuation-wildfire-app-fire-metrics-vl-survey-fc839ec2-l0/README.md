# EOC Evacuation Wildfire App Fire Metrics VL — survey

WorldWideView Rust data-source package for `arcgis.fc839ec24885.l0`.

ArcGIS FeatureServer layer 'survey' from 'EOC Evacuation Wildfire App Fire Metrics VL'. This is a view layer of the internal EOC Fire Response Metrics survey form. This view layer is consumed by the Wildfire & Evacuation Dashboard and will be used to communicate relevant fire and response information during a wildfire incident.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc839ec248854b97bee883b35af10829
- Service: https://services1.arcgis.com/UvqJJ6GFv4u5BZQj/arcgis/rest/services/EOC_Evacuation_Wildfire_App_Fire_Metrics_VL/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `CountyofNevada`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
