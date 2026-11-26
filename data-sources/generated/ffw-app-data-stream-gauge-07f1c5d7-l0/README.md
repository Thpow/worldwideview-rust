# FFW App Data — Stream Gauge

WorldWideView Rust data-source package for `arcgis.07f1c5d7132b.l0`.

ArcGIS FeatureServer layer 'Stream_Gauge' from 'FFW_App_Data'. ffw wiski

- ArcGIS item: https://www.arcgis.com/home/item.html?id=07f1c5d7132b4e0f99b8338dcec89259
- Service: https://services1.arcgis.com/d0ZCwU7eGKVeNiEE/arcgis/rest/services/FFW_App_Data/FeatureServer
- Layer: `Stream_Gauge` (`esriGeometryPoint`)
- Owner: `snc.bcolgan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
