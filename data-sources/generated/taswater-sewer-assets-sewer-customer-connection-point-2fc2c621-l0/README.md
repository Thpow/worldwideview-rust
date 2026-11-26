# TasWater Sewer Assets — Sewer Customer Connection Point

WorldWideView Rust data-source package for `arcgis.2fc2c62185b2.l0`.

ArcGIS FeatureServer layer 'Sewer Customer Connection Point' from 'TasWater Sewer Assets'. TasWater's Sewer Network Assets. Layers are updated on a weekly basis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2fc2c62185b245a4a796fa540d229b73
- Service: https://services6.arcgis.com/XdtIGeUQDHQQSjIq/arcgis/rest/services/TW_Sewer_Simple/FeatureServer
- Layer: `Sewer Customer Connection Point` (`esriGeometryPoint`)
- Owner: `TasWaterSpatial`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
