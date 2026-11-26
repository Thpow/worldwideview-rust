# CCI RG inventories — CCI Inventories

WorldWideView Rust data-source package for `arcgis.855b4191baa3.l0`.

ArcGIS FeatureServer layer 'CCI_Inventories' from 'CCI_RG_inventories_WFL1'. Rock glacier inventory using InSAR (kinematical approach) developped in the framework of the CCI Permafrots project

- ArcGIS item: https://www.arcgis.com/home/item.html?id=855b4191baa34609b0a5c4472648a1d4
- Service: https://services1.arcgis.com/IKb64LX6xMARlx1c/arcgis/rest/services/CCI_RG_inventories_WFL1/FeatureServer
- Layer: `CCI_Inventories` (`esriGeometryPoint`)
- Owner: `reynald.delaloye@unifr.ch_Unifr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
