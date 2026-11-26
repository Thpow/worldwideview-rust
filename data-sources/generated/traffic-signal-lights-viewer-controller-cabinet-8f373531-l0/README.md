# Traffic Signal Lights Viewer — Controller Cabinet

WorldWideView Rust data-source package for `arcgis.8f373531b938.l0`.

ArcGIS FeatureServer layer 'Controller Cabinet' from 'Traffic Signal Lights Viewer'. Traffic Signal layers for use by public works.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f373531b938421b8e6597ae600b3db0
- Service: https://services1.arcgis.com/XxHmL09eFqJWI0gE/arcgis/rest/services/Traffic_Signal_Lights_Viewer/FeatureServer
- Layer: `Controller Cabinet` (`esriGeometryPoint`)
- Owner: `BismarckGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
