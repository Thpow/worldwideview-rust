# Demo Philadelphia Crime — Crime Incidents

WorldWideView Rust data-source package for `arcgis.e63a5d3be52b.l0`.

ArcGIS FeatureServer layer 'Crime_Incidents' from 'Demo Philadelphia Crime'. Note: Data is not real. Data spans from 2016 to 2021. The layer is filtered to within the last year.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e63a5d3be52b466eac6a75ed6e255087
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Philadelphia_Crime_Map_WFL1/FeatureServer
- Layer: `Crime_Incidents` (`esriGeometryPoint`)
- Owner: `esri_dashboardpub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
