# Arizona Military Training Routes (MTR) Buffers

WorldWideView Rust data-source package for `arcgis.a5f9dbf580c8.l2`.

ArcGIS FeatureServer layer 'Military Training Routes (MTR) Buffers' from 'Arizona Military Training Routes (MTR) Buffers'. This data set represents Military Training Routes (MTRs) in Arizona and their associated buffers. MTRs are routes used by military aircraft to maintain proficiency in tactical flying. It is maintained by ASLD and is updated as needed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5f9dbf580c84d56838caaa60f40f8d1
- Service: https://services6.arcgis.com/clPWQMwZfdWn4MQZ/arcgis/rest/services/Military_Training_Routes_Buffers/FeatureServer
- Layer: `Military Training Routes (MTR) Buffers` (`esriGeometryPolygon`)
- Owner: `data_azgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
