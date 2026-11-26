# WUI and Priority Landscapes-- Pest & Drought — Wildland Urban Interface

WorldWideView Rust data-source package for `arcgis.2db743900a5c.l0`.

ArcGIS FeatureServer layer 'Wildland Urban Interface' from 'WUI and Priority Landscapes-- Pest & Drought'. Feature layer that contains multiple datasets: Wildland Urban interface and Priority landscape: Pest & Drought areas. Both data layers developed and produced by CALFIRE FRAP. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2db743900a5c43fcb81c31f00baac010
- Service: https://services9.arcgis.com/rQvDDp7SSwA0WG12/arcgis/rest/services/Existing_Conditions_WUI_and_Pest_Drought_Simple/FeatureServer
- Layer: `Wildland Urban Interface` (`esriGeometryPolygon`)
- Owner: `benweise`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
