# 500 Cities Project All Measures 2017 — Cities 2017

WorldWideView Rust data-source package for `arcgis.7f48652a3542.l0`.

ArcGIS FeatureServer layer 'Cities_2017' from '500 Cities Project All Measures 2017'. 500 Cities Project: Local data for better health, 2017 --- This service provides Centers for Disease Control and Prevention 500 Cities Project 2019 release data at city and census tract levels for 28 health-related measures.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f48652a35424b97b2bc2542c4ef26ae
- Service: https://services3.arcgis.com/ZvidGQkLaDJxRSJ2/arcgis/rest/services/500Cities_allMeasures_2017/FeatureServer
- Layer: `Cities_2017` (`esriGeometryPoint`)
- Owner: `data_cdc_places`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
