# Climate Indicator APRIL Snowpack

WorldWideView Rust data-source package for `arcgis.d02cf5426552.l2`.

ArcGIS FeatureServer layer 'CLIMATE_INDICATOR_APRIL_SNOWPACK' from 'Climate Indicator April Snowpack, 1955–2021 (EPA 2022)'. This EPA content item depicts climate change indicators developed by the U.S. Environmental Protection Agency's Office of Air and Radiation. These data reveal trends in April snowpack in the western United States, measured in terms of snow water equivalent.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d02cf542655245e2b18480680f9779d9
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/CLM___Climate_Indicator_April_Snowpack__EPA_/FeatureServer
- Layer: `CLIMATE_INDICATOR_APRIL_SNOWPACK` (`esriGeometryPoint`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
