# US Drought Monitor (lfagin3@ucla.edu gisucla)

WorldWideView Rust data-source package for `arcgis.c4bc760c0c82.l0`.

ArcGIS FeatureServer layer 'US_Drought_Monitor' from 'US_Drought_Monitor'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4bc760c0c8247a6a2d9cd6e65efd281
- Service: https://services7.arcgis.com/2hYXmwteFLemN5bW/arcgis/rest/services/US_Drought_Monitor/FeatureServer
- Layer: `US_Drought_Monitor` (`esriGeometryPolygon`)
- Owner: `lfagin3@ucla.edu_gisucla`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
