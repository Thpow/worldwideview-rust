# OH Safe Room — SR Location

WorldWideView Rust data-source package for `arcgis.ce24d072f617.l0`.

ArcGIS FeatureServer layer 'SR_Location' from 'OH Safe Room: By HH Location'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce24d072f6174e17acac0d8faa0cbeb1
- Service: https://services6.arcgis.com/zxOMWqh0yAD6mMsJ/arcgis/rest/services/SR_Location/FeatureServer
- Layer: `SR_Location` (`esriGeometryPoint`)
- Owner: `mitigation_oema`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
