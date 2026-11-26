# WGS84 WebMercator Wildfire System Hardening — SH POINT (PSPS Viz Map Admin PRD)

WorldWideView Rust data-source package for `arcgis.4a4efbec2a83.l0`.

ArcGIS FeatureServer layer 'SH_POINT' from 'WGS84_WebMercator_Wildfire_SystemHardening'. Includes strengthening the electric system with stronger poles, covered power lines and targeted undergrounding of electric lines to further reduce wildfire risks and better withstand severe weather.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a4efbec2a834134b8277cdca3cc7cc9
- Service: https://services2.arcgis.com/mJaJSax0KPHoCNB6/arcgis/rest/services/WGS84_WebMercator_Wildfire_SystemHardening/FeatureServer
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
