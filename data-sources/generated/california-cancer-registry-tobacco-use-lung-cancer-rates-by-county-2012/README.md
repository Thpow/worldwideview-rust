# CA counties 2010 vars

WorldWideView Rust data-source package for `arcgis.ca29049de3d4.l48`.

ArcGIS FeatureServer layer 'CA_counties_2010_vars' from 'California Cancer Registry Tobacco Use & Lung Cancer Rates by County (2012-2021)'. California Cancer Registry county level data for the time periods 2012-2021 and 2017-2021 on smoking history and lung cancer incidence and mortality. Source: CCR (https://www.ccrcal.org/learn-about-ccr/)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca29049de3d44c2ea9e0caaa423b473a
- Service: https://services7.arcgis.com/J9jeXlOE0ttzzuBr/arcgis/rest/services/CA_counties_2010_smokingHistory_lungCancer/FeatureServer
- Layer: `CA_counties_2010_vars` (`esriGeometryPolygon`)
- Owner: `lisa.douangchai_cancer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
