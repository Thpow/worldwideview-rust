# SRS Feature Service — SPS Schools

WorldWideView Rust data-source package for `arcgis.851d7755cd6f.l7`.

ArcGIS FeatureServer layer 'SPS Schools' from 'SRS Feature Service'. SPS Walking Routes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=851d7755cd6f4a258a9f2b1b6e4291ba
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/SRS_Feature_Service/FeatureServer
- Layer: `SPS Schools` (`esriGeometryPoint`)
- Owner: `Transportation_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
