# 日本の火山 — jma volcano

WorldWideView Rust data-source package for `arcgis.fd42ee3cdc7f.l0`.

ArcGIS FeatureServer layer 'jma_volcano' from '日本の火山'. 日本の火山のポイント

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd42ee3cdc7f4439a6d960a2df2a75d4
- Service: https://services.arcgis.com/TcQTzc010Cdx1gPF/arcgis/rest/services/jma_volcano/FeatureServer
- Layer: `jma_volcano` (`esriGeometryPoint`)
- Owner: `ejgovdata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
