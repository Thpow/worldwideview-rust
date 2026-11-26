# WGS84 WebMercator Wildfire System Hardening — SH POINT

WorldWideView Rust data-source package for `arcgis.c956fc1a3466.l0`.

ArcGIS FeatureServer layer 'SH_POINT' from 'WGS84_WebMercator_Wildfire_System_Hardening'. Includes strengthening the electric system with stronger poles, covered power lines and targeted undergrounding of electric lines to further reduce wildfire risks and better withstand severe weather

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c956fc1a34664ec49bdffec84e9c7a4f
- Service: https://services2.arcgis.com/mJaJSax0KPHoCNB6/arcgis/rest/services/WGS84_WebMercator_Wildfire_System_Hardening/FeatureServer
- Layer: `SH_POINT` (`esriGeometryMultipoint`)
- Owner: `PSPSVizMapAdmin_PRD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
