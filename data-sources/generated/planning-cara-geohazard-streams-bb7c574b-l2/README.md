# Planning CARA Geohazard — Streams

WorldWideView Rust data-source package for `arcgis.bb7c574bfdc4.l2`.

ArcGIS FeatureServer layer 'Streams' from 'Planning_CARA_GEOHAZARD'. CARA & Geohazard Layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb7c574bfdc4406893c22b1fe7a4beea
- Service: https://services7.arcgis.com/NURlY7V8UHl6XumF/arcgis/rest/services/Planning_CARA_GEOHAZARD/FeatureServer
- Layer: `Streams` (`esriGeometryPolyline`)
- Owner: `BC_014`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
