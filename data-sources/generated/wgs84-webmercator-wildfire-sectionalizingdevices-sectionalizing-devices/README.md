# WGS84 WebMercator Wildfire Sectionalizing Devices

WorldWideView Rust data-source package for `arcgis.47a003058747.l0`.

ArcGIS FeatureServer layer 'Sectionalizing Devices' from 'WGS84_WebMercator_Wildfire_SectionalizingDevices'. Separate the electric grid into smaller sections allowing PG&E to de-energize targeted areas during severe weather and fire conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47a003058747440ea7ec79d08aad3096
- Service: https://services2.arcgis.com/mJaJSax0KPHoCNB6/arcgis/rest/services/WGS84_WebMercator_Wildfire_SectionalizingDevices/FeatureServer
- Layer: `Sectionalizing Devices` (`esriGeometryPoint`)
- Owner: `PSPSVizMapAdmin_PRD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
