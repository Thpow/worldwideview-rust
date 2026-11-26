# Environment — Vegetation

WorldWideView Rust data-source package for `arcgis.d0bd6c549b3f.l6`.

ArcGIS FeatureServer layer 'Vegetation' from 'Environment'. Ku-ring-gai Council Environment Web Layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0bd6c549b3f4418a5021b10a0c57285
- Service: https://services7.arcgis.com/iKtcKBgui9r9RlAJ/arcgis/rest/services/Environment/FeatureServer
- Layer: `Vegetation` (`esriGeometryPolygon`)
- Owner: `gisscheduler`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
