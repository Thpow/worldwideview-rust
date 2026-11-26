# List of Amenities — MOE Schools

WorldWideView Rust data-source package for `arcgis.93f14f8f1b52.l1`.

ArcGIS FeatureServer layer 'MOE Schools' from 'List of Amenities'. This map shows the locations of different categories of schools ranging from Primary, Secondary, Mixed levels and Pre-Univerisity schools under MOE in Singapore. Dataset include information about level, gender and type of school. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=93f14f8f1b524f039aac0c6aef377db5
- Service: https://services5.arcgis.com/XqaKEQIgV03geG0E/arcgis/rest/services/MOE_Schools/FeatureServer
- Layer: `MOE Schools` (`esriGeometryPoint`)
- Owner: `GY_admin7`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
