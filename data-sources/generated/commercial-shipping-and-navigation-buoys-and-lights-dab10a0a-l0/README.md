# Commercial Shipping and Navigation — Buoys and Lights

WorldWideView Rust data-source package for `arcgis.dab10a0a9dc9.l0`.

ArcGIS FeatureServer layer 'Buoys and Lights' from 'Commercial Shipping and Navigation'. The Rhode Island Ocean SAMP, or Ocean Special Area Management Plan, will define use zones for Rhode Island?s offshore waters through a research and planning process that integrates the best available science with open public input and involvement.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dab10a0a9dc94a3b96c3f967721a0a99
- Service: https://services2.arcgis.com/S8zZg9pg23JUEexQ/arcgis/rest/services/Commercial_Shipping_and_Navigation/FeatureServer
- Layer: `Buoys and Lights` (`esriGeometryPoint`)
- Owner: `URIEDC_cdamon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
