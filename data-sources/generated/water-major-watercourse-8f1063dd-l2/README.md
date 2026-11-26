# Water — Major Watercourse

WorldWideView Rust data-source package for `arcgis.8f1063dd2312.l2`.

ArcGIS FeatureServer layer 'Major Watercourse' from 'Water'. Water Data for the Terrain NRM region

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f1063dd2312422dad78fddbfa6835b2
- Service: https://services3.arcgis.com/EksqEpNbvM07IZjR/arcgis/rest/services/TerrainNRM_Water/FeatureServer
- Layer: `Major Watercourse` (`esriGeometryPolyline`)
- Owner: `sharleneb`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
