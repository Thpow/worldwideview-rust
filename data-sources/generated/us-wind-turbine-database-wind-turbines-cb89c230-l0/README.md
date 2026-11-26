# US Wind Turbine Database — Wind Turbines

WorldWideView Rust data-source package for `arcgis.cb89c230f4d4.l0`.

ArcGIS FeatureServer layer 'Wind Turbines' from 'US Wind Turbine Database'. Land-based and offshore wind turbines in the United States from USGS USWTDB.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb89c230f4d44163abd62eb18b0b94dd
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/US_Wind_Turbine_Database/FeatureServer
- Layer: `Wind Turbines` (`esriGeometryPoint`)
- Owner: `esri_landscape2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
