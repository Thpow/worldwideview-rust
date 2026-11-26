# DEV WGS84 WebMercator Wildfire Sectionalizing Devices

WorldWideView Rust data-source package for `arcgis.091029742a24.l0`.

ArcGIS FeatureServer layer 'Sectionalizing Devices' from 'DEV_WGS84_WebMercator_Wildfire_SectionalizingDevices'. Separate the electric grid into smaller sections allowing PG&E to de-energize targeted areas during severe weather and fire conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=091029742a2442168220b3f414218c7f
- Service: https://services9.arcgis.com/q5DTBtIqgaEcBe1j/arcgis/rest/services/DEV_WGS84_WebMercator_Wildfire_SectionalizingDevices/FeatureServer
- Layer: `Sectionalizing Devices` (`esriGeometryPoint`)
- Owner: `PSPSVizMapPublisher_QA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
