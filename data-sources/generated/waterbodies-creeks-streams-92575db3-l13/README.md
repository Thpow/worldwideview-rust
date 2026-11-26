# Waterbodies — Creeks & Streams

WorldWideView Rust data-source package for `arcgis.92575db33e0d.l13`.

ArcGIS FeatureServer layer 'Creeks & Streams' from 'Waterbodies'. Water features in Wilson County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=92575db33e0d4963bcf844de08c2b563
- Service: https://services2.arcgis.com/0lW6bjFI0RIjy5uB/arcgis/rest/services/Waterbodies/FeatureServer
- Layer: `Creeks & Streams` (`esriGeometryPolyline`)
- Owner: `jphillips`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
