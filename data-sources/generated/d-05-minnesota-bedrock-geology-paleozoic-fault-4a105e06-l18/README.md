# D-05, Minnesota Bedrock Geology — paleozoic fault

WorldWideView Rust data-source package for `arcgis.4a105e06b129.l18`.

ArcGIS FeatureServer layer 'paleozoic_fault' from 'D-05, Minnesota Bedrock Geology'. Detailed multi-layered geologic feature service of Minnesota's bedrock, featuring Precambrian, Paleozoic, and Mesozoic units along with structural features including faults and dikes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a105e06b129469da3ab2e29adf936a7
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/D_05_Bedrock_Geology_2025/FeatureServer
- Layer: `paleozoic_fault` (`esriGeometryPolyline`)
- Owner: `mgsgis_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
