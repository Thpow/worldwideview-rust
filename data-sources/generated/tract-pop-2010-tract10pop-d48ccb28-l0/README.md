# Tract Pop 2010 — Tract10Pop

WorldWideView Rust data-source package for `arcgis.d48ccb286080.l0`.

ArcGIS FeatureServer layer 'Tract10Pop' from 'Tract Pop 2010'. A polygon feature class of the 2010 US Census Tract Pop boundaries within Miami-Dade County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d48ccb2860804468aef0123cd4509dae
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/Tract10Pop_gdb/FeatureServer
- Layer: `Tract10Pop` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
