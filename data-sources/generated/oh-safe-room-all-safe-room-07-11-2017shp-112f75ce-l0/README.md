# OH Safe Room

WorldWideView Rust data-source package for `arcgis.112f75ceb8ab.l0`.

ArcGIS FeatureServer layer '07_11_2017shp' from 'OH Safe Room: All Safe Room'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=112f75ceb8ab48fbbc113161ecdb8fe2
- Service: https://services6.arcgis.com/zxOMWqh0yAD6mMsJ/arcgis/rest/services/07_11_2017shp/FeatureServer
- Layer: `07_11_2017shp` (`esriGeometryPoint`)
- Owner: `mitigation_oema`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
