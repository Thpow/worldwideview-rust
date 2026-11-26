# Arizona Military Training Routes (MTR)

WorldWideView Rust data-source package for `arcgis.80d7043ba2f0.l0`.

ArcGIS FeatureServer layer 'MTR' from 'Arizona Military Training Routes (MTR)'. This data set represents Military Training Routes (MTRs) in Arizona, which are routes used by military aircraft to maintain proficiency in tactical flying. It is maintained by ASLD and is updated as needed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80d7043ba2f04c49bd58eff39013b8e0
- Service: https://services6.arcgis.com/clPWQMwZfdWn4MQZ/arcgis/rest/services/Military_Training_Routes/FeatureServer
- Layer: `MTR` (`esriGeometryPolyline`)
- Owner: `data_azgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
