# U.S. Monthly Historical Climate

WorldWideView Rust data-source package for `arcgis.b8df6517ceac.l0`.

ArcGIS FeatureServer layer 'U.S. Monthly Historical Climate' from 'U.S. Historical Climate - Monthly Averages for GHCN-D Stations for 1981 - 2010'. Historical U.S. Monthly Average Temperature and Precipitation from Global Historical Climate Network - Daily (GHCN-D) from 1981 through 2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8df6517ceac42af9ab483089296ed04
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_GHCND_ACIS_Monthly/FeatureServer
- Layer: `U.S. Monthly Historical Climate` (`esriGeometryPoint`)
- Owner: `esri_observations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
