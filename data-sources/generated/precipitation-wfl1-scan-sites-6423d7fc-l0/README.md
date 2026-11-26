# Precipitation — SCAN Sites

WorldWideView Rust data-source package for `arcgis.6423d7fcab66.l0`.

ArcGIS FeatureServer layer 'SCAN Sites' from 'Precipitation_WFL1'. This map depicts the percent normal precipitation with the Utah watershed basins. Data was manually input using the values obtained from the NRCS monthly precipitation plotly charts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6423d7fcab6645f0b5da348ebcf9cfd3
- Service: https://services1.arcgis.com/wQnFk5ouCfPzTlPw/arcgis/rest/services/Precipitation_WFL1/FeatureServer
- Layer: `SCAN Sites` (`esriGeometryPoint`)
- Owner: `scondon@esri.com_prof_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
