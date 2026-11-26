# Cooling Centers Public — Cooling Centers Source

WorldWideView Rust data-source package for `arcgis.5a5e86cf75f2.l0`.

ArcGIS FeatureServer layer 'CoolingCenters_Source' from 'Cooling Centers Public'. Cooling centers set up by local partners to temporarily deal with health effects caused by extremely hot temperatures. Data is provided by local partners and Marion County, maintained by MCEM.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a5e86cf75f24626ada06fc76ffa4b83
- Service: https://services1.arcgis.com/sYGZnQPdJ0azuLyn/arcgis/rest/services/Cooling_Centers_Public/FeatureServer
- Layer: `CoolingCenters_Source` (`esriGeometryPoint`)
- Owner: `acrateau@mc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
