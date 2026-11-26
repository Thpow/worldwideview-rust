# EH Data Loader View — Essex Street Lighting

WorldWideView Rust data-source package for `arcgis.9a709dce3cad.l6`.

ArcGIS FeatureServer layer 'Essex_Street_Lighting' from 'EH_Data_Loader_View'. For system data to be loaded into Arc GIS

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9a709dce3cad4614900fe9d77f1b9c69
- Service: https://services-eu1.arcgis.com/48zF6lPtAjyLTDSU/arcgis/rest/services/EH_Data_Loader_View/FeatureServer
- Layer: `Essex_Street_Lighting` (`esriGeometryPoint`)
- Owner: `EssexAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
