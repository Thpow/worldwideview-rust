# CID Transportation Layers — Ferry Terminals

WorldWideView Rust data-source package for `arcgis.33b7ac32e7b9.l1`.

ArcGIS FeatureServer layer 'Ferry_Terminals' from 'CID Transportation Layers'. Included are multiple data layers related to transportation. Refer to the table below for data source specifics: source organization, applied modifications, and direct access to the original dataset. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33b7ac32e7b94de4896a507a97beb67e
- Service: https://services.arcgis.com/r4A0V7UzH9fcLVvv/arcgis/rest/services/CID_Transportation_Layers/FeatureServer
- Layer: `Ferry_Terminals` (`esriGeometryPoint`)
- Owner: `DBAK_DEWBERRY`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
