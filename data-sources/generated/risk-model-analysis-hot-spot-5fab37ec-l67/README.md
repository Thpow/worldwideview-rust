# RISK MODEL Analysis — HOT SPOT

WorldWideView Rust data-source package for `arcgis.5fab37ec38da.l67`.

ArcGIS FeatureServer layer 'HOT_SPOT' from 'RISK_MODEL_ANALYSIS'. Intent is to further analyze event disposition, probabilities, and risks in Africa using FSI, ACLED, ad COUP data. Data currency 2017- updated MAY2022

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5fab37ec38da431b9a9857a24da5c0d5
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/arcgis/rest/services/RISK_MODEL_ANALYSIS/FeatureServer
- Layer: `HOT_SPOT` (`esriGeometryPolygon`)
- Owner: `adeange6_GISandData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
