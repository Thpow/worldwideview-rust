# Data Centers for Build Out — substations

WorldWideView Rust data-source package for `arcgis.10d02c814a5f.l0`.

ArcGIS FeatureServer layer 'substations' from 'Data Centers for Build_Out'. Data centers for addition to Build-Out Analysis

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10d02c814a5f42d5ac842c36631e2415
- Service: https://services2.arcgis.com/0Q7l03Ls62VG0fy4/arcgis/rest/services/Data_Centers_for_Build_Out/FeatureServer
- Layer: `substations` (`esriGeometryPoint`)
- Owner: `jmccleary@pwcgov.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
