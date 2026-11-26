# Mountain Passes — Pass

WorldWideView Rust data-source package for `arcgis.8a7a2582739e.l0`.

ArcGIS FeatureServer layer 'Pass' from 'Mountain Passes'. Named Passes, gaps, and similar features along the PCT created from Halfmile 2018 dataset and USGS Topo maps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a7a2582739e48f2ae532c9f67622ab0
- Service: https://services5.arcgis.com/ZldHa25efPFpMmfB/arcgis/rest/services/Mountain_Passes/FeatureServer
- Layer: `Pass` (`esriGeometryPoint`)
- Owner: `PCTA_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
