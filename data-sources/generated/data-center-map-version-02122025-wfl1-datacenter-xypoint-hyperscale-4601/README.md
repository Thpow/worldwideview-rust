# datacenter XYpoint Hyperscale

WorldWideView Rust data-source package for `arcgis.4601fa35fb94.l2`.

ArcGIS FeatureServer layer 'datacenter_XYpoint_Hyperscale' from 'Data Center Map _Version 02122025__WFL1'. This is initial mapping idea for the data center and relevant factors

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4601fa35fb944206b935951316311ef0
- Service: https://services.arcgis.com/kbDdtKcFi2adamXa/arcgis/rest/services/Data_Center_Map__Version_02122025__WFL1/FeatureServer
- Layer: `datacenter_XYpoint_Hyperscale` (`esriGeometryPoint`)
- Owner: `sg3328@bu.edu_bucas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
