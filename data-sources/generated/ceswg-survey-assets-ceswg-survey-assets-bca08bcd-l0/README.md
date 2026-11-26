# CESWG Survey Assets

WorldWideView Rust data-source package for `arcgis.bca08bcdd035.l0`.

ArcGIS FeatureServer layer 'CESWG Survey Assets' from 'CESWG Survey Assets'. CESWG survey vessel information including status, office, & capabilities. This feature service will be used in USACE navigation restoration recovery operations to support mission planning and execution.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bca08bcdd0354891b57538db42bd636c
- Service: https://services2.arcgis.com/Lyb3EnSIm9Hcc5Fv/arcgis/rest/services/CESWG_Survey_Assets/FeatureServer
- Layer: `CESWG Survey Assets` (`esriGeometryPoint`)
- Owner: `ceswg-od`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
