# Vicmap Transport — Road Infrastructure - Vicmap Transport (TR ROAD Infrastructure)

WorldWideView Rust data-source package for `arcgis.9642c88db128.l0`.

ArcGIS FeatureServer layer 'Road Infrastructure - Vicmap Transport (TR_ROAD_INFRASTRUCTURE)' from 'Vicmap Transport'. Vicmap Transport provides an accurate representation of Victoria’s statewide road, rail and airport assets. It is used in a variety of applications, particularly in emergency services, route management, logistics planning and development.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9642c88db1284027b41a91b0abd72dfe
- Service: https://services-ap1.arcgis.com/P744lA0wf4LlBZ84/arcgis/rest/services/Vicmap_Transport/FeatureServer
- Layer: `Road Infrastructure - Vicmap Transport (TR_ROAD_INFRASTRUCTURE)` (`esriGeometryPoint`)
- Owner: `Vicmap_Prod`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
