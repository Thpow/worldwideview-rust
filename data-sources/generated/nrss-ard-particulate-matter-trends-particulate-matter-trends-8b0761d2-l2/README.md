# NRSS ARD Particulate Matter Trends

WorldWideView Rust data-source package for `arcgis.8b0761d2e3cb.l2`.

ArcGIS FeatureServer layer 'Particulate_Matter_Trends' from 'NRSS ARD Particulate Matter Trends'. These features are used in the ARD Big Picture StoryMap. The layers show the conditions and trends of various air quality parameters measured at national parks.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b0761d2e3cb49ba8e2ae63fdd288a40
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/Particulate_Matter_Trends/FeatureServer
- Layer: `Particulate_Matter_Trends` (`esriGeometryPoint`)
- Owner: `KsienyaTaylor@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
