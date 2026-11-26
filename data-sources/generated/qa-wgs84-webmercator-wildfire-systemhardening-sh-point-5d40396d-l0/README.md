# QA WGS84 WebMercator Wildfire System Hardening — SH POINT

WorldWideView Rust data-source package for `arcgis.5d40396d00ec.l0`.

ArcGIS FeatureServer layer 'SH_POINT' from 'QA_WGS84_WebMercator_Wildfire_SystemHardening'. Includes strengthening the electric system with stronger poles, covered power lines and targeted undergrounding of electric lines to further reduce wildfire risks and better withstand severe weather.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d40396d00ec4a939c9778500dc1c420
- Service: https://services9.arcgis.com/q5DTBtIqgaEcBe1j/arcgis/rest/services/QA_WGS84_WebMercator_Wildfire_SystemHardening/FeatureServer
- Layer: `SH_POINT` (`esriGeometryMultipoint`)
- Owner: `PSPSVizMapPublisher_QA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
