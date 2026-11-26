# RRWA Feature Layers — Boat Launch

WorldWideView Rust data-source package for `arcgis.5c0226a94276.l0`.

ArcGIS FeatureServer layer 'Boat Launch' from 'RRWA_FeatureLayers'. Feature service hosting the Russian River Watershed Atlas layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c0226a942764974bc94f87f6c72e812
- Service: https://services9.arcgis.com/S87ZWifpvPdYZ4nJ/arcgis/rest/services/RRWA_2024_Webmap/FeatureServer
- Layer: `Boat Launch` (`esriGeometryPoint`)
- Owner: `RRWA_Publisher_WYA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
