# PFAS V1 - Waterkeeper Monitor Points: All_Results

WorldWideView Rust data-source package for `arcgis.2b6092b78728.l0`.

ArcGIS FeatureServer layer 'All_Results' from 'PFAS V1 - Waterkeeper Monitor Points'. This is a view layer of source data. These data are a subset of the Cyclopure Sampling results showing only the analytes that are above detection thresholds. The data are used in a web map and web app summarizing PFAS concerns in US waterways.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b6092b787284e7098911eecbcb78f3e
- Service: https://services5.arcgis.com/hEkStteCvWjRBrR0/arcgis/rest/services/CyclopureResults_4Oct2022_(view)/FeatureServer
- Layer: `All_Results` (`esriGeometryPoint`)
- Owner: `WaterkeeperDatabase`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
