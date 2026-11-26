# 500 Cities Project All Measures 2016 — Cities 2016

WorldWideView Rust data-source package for `arcgis.04bd589e13c2.l0`.

ArcGIS FeatureServer layer 'Cities_2016' from '500 Cities Project All Measures 2016'. 500 Cities Project: Local data for better health, 2016 --- This service provides Centers for Disease Control and Prevention 500 Cities Project 2018 release data at city and census tract level for 28 health related measures.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04bd589e13c242d98de43e78f90d0d3f
- Service: https://services3.arcgis.com/ZvidGQkLaDJxRSJ2/arcgis/rest/services/500Cities_allMeasures_2016/FeatureServer
- Layer: `Cities_2016` (`esriGeometryPoint`)
- Owner: `data_cdc_places`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
