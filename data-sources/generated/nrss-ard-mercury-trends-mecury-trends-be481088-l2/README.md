# NRSS ARD Mercury Trends — Mecury Trends

WorldWideView Rust data-source package for `arcgis.be4810880420.l2`.

ArcGIS FeatureServer layer 'Mecury_Trends' from 'NRSS ARD Mercury Trends'. These features are used in the ARD Big Picture StoryMap. The layers show the conditions and trends of various air quality parameters measured at national parks.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be48108804204a70a3ee867264b580fe
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/Mercury_Trends/FeatureServer
- Layer: `Mecury_Trends` (`esriGeometryPoint`)
- Owner: `KsienyaTaylor@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
