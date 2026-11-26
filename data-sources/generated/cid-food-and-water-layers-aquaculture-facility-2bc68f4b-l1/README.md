# CID Food and Water Layers — Aquaculture Facility

WorldWideView Rust data-source package for `arcgis.2bc68f4bf804.l1`.

ArcGIS FeatureServer layer 'Aquaculture_Facility' from 'CID Food and Water Layers'. Included are multiple data layers related to food and water. Refer to the table below for data source specifics: source organization, applied modifications, and direct access to the original dataset. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2bc68f4bf8044bcf9ba0493dc1636ed5
- Service: https://services.arcgis.com/r4A0V7UzH9fcLVvv/arcgis/rest/services/CID_Food_and_Water_Layers/FeatureServer
- Layer: `Aquaculture_Facility` (`esriGeometryPoint`)
- Owner: `DBAK_DEWBERRY`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
