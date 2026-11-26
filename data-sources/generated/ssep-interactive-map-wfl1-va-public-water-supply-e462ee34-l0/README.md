# SSEP Interactive Map — VA Public Water Supply

WorldWideView Rust data-source package for `arcgis.e462ee345e37.l0`.

ArcGIS FeatureServer layer 'VA_Public_Water_Supply' from 'SSEP Interactive Map_WFL1'. This map has public water source, public schools, and parcels of land that will be effected by the proposed Natural Gas Pipeline: Southeast Supply Enhancement Project (SSEP) . The pipeline routes are digitized by FracTracker Alliance, 12 March 2024, updated July 2024 from FERC documents.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e462ee345e37450d9bc93674e8574f2b
- Service: https://services2.arcgis.com/wdQEqhSQSuYA89VW/arcgis/rest/services/SSEP_Interactive_Map_WFL1/FeatureServer
- Layer: `VA_Public_Water_Supply` (`esriGeometryPoint`)
- Owner: `pearsonwf`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
