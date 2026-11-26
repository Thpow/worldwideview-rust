# Bureau of Labor Statistics Monthly Unemployment (latest 14 months) — Country

WorldWideView Rust data-source package for `arcgis.993b8c64a67a.l0`.

ArcGIS FeatureServer layer 'Country' from 'Bureau of Labor Statistics Monthly Unemployment (latest 14 months)'. This layer shows Bureau of Labor Statistics (BLS) unemployment figures in the U.S. for the latest available 14 months of data available. The pattern is shown by states, counties, and nationally.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=993b8c64a67a4c6faa44a91846547786
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/BLS_Monthly_Unemployment_Current_14_Months/FeatureServer
- Layer: `Country` (`esriGeometryPolygon`)
- Owner: `esri_demographics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
