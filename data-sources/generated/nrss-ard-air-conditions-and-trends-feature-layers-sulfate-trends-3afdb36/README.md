# NRSS ARD Air Conditions and Trends Feature Layers — Sulfate Trends

WorldWideView Rust data-source package for `arcgis.3afdb36fb03b.l26`.

ArcGIS FeatureServer layer 'Sulfate Trends' from 'NRSS ARD Air Conditions and Trends Feature Layers'. These features are used in the ARD Big Picture StoryMap. The layers show the conditions and trends of various air quality parameters measured at national parks.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3afdb36fb03b441d9ebfdfc33783947a
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/Air_Conditions_and_Trends_2020/FeatureServer
- Layer: `Sulfate Trends` (`esriGeometryPoint`)
- Owner: `KsienyaTaylor@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
