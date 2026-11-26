# Conserved Land Inventory

WorldWideView Rust data-source package for `arcgis.88a74834708b.l0`.

ArcGIS FeatureServer layer 'ConservedLandInventory' from 'Conserved Land Inventory'. The initial Vermont, Conserved Lands Inventory, responding to § 2803 (2) of Act 59, The Community Resilience and Biodiversity Protection Act.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=88a74834708b4861a7e8f8d329d8b9e3
- Service: https://services5.arcgis.com/Uzks6LSde6r23wwG/arcgis/rest/services/Conserved_Land_Inventory_Public_View/FeatureServer
- Layer: `ConservedLandInventory` (`esriGeometryPolygon`)
- Owner: `vtanrgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
