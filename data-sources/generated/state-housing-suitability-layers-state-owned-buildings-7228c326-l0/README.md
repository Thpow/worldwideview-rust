# State Housing Suitability Layers — State-Owned Buildings

WorldWideView Rust data-source package for `arcgis.7228c326dcd2.l0`.

ArcGIS FeatureServer layer 'State-Owned Buildings' from 'State Housing Suitability Layers'. Additional data layers to enhance the web app for low-no income housing initiative. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7228c326dcd2438fadd59decca611479
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/State_Housing_Suitability_Layers/FeatureServer
- Layer: `State-Owned Buildings` (`esriGeometryPoint`)
- Owner: `paul.platosh_CFO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
