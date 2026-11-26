# NFDRS ERC and BI Percentiles and Trends — RAWS

WorldWideView Rust data-source package for `arcgis.db8921ba6baa.l0`.

ArcGIS FeatureServer layer 'RAWS' from 'NFDRS ERC and BI Percentiles and Trends'. Service of Remote Automated Weather Stations (RAWS) and Predictive Service Areas (PSAs) with attributes for observed and forecasted percentiles and trends for Energy Release Component and Burning Index.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db8921ba6baa4444bd867aab3e69260e
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/NFDRS_ERC_and_BI_Percentiles_and_Trends/FeatureServer
- Layer: `RAWS` (`esriGeometryPoint`)
- Owner: `RMA_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
