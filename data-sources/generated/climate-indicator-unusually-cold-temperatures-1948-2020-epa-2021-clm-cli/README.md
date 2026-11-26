# CLM - Climate Indicator Unusually Cold Temperatures

WorldWideView Rust data-source package for `arcgis.85c21aadcb62.l0`.

ArcGIS FeatureServer layer 'CLM - Climate Indicator Unusually Cold Temperatures (EPA)' from 'Climate Indicator Unusually Cold Temperatures, 1948–2020 (EPA 2021)'. This EPA content item depicts climate change indicators developed by the U.S. Environmental Protection Agency's Office of Air and Radiation. These data show trends in unusually cold temperatures at individual weather stations that have operated consistently since 1948.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85c21aadcb624c8fbf9fa27c0419aedc
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/CLM___Climate_Indicator_Unusually_Cold_Temperatures__EPA_/FeatureServer
- Layer: `CLM - Climate Indicator Unusually Cold Temperatures (EPA)` (`esriGeometryPoint`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
