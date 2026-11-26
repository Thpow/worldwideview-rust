# CLM - Climate Indicator Snow-to-precipitation Ratio

WorldWideView Rust data-source package for `arcgis.d613443897d7.l1`.

ArcGIS FeatureServer layer 'CLM - Climate Indicator Snow-to-precipitation Ratio Significant (EPA)' from 'Climate Indicator Snow-to-precipitation Ratio, 1949–2020 (EPA 2021)'. This EPA content item depicts climate change indicators developed by the U.S. Environmental Protection Agency's Office of Air and Radiation. These data show the percentage change in winter snow-to-precipitation ratio from 1949 to 2020 at 177 weather stations in the contiguous 48 states.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d613443897d745d2b3ab54fe3981f633
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/CLM___Climate_Indicator_Snow_to_precipitation_Ratio__EPA_/FeatureServer
- Layer: `CLM - Climate Indicator Snow-to-precipitation Ratio Significant (EPA)` (`esriGeometryPoint`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
