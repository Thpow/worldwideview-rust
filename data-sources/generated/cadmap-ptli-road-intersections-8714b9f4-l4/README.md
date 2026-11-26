# Cadmap PtLI — Road Intersections

WorldWideView Rust data-source package for `arcgis.8714b9f481dd.l4`.

ArcGIS FeatureServer layer 'Road_Intersections' from 'CADMAP_PtLI'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8714b9f481dd4538bac8d00f79408396
- Service: https://services5.arcgis.com/nMZadKoFzy6dT2f8/arcgis/rest/services/CADMAP_PtLI/FeatureServer
- Layer: `Road_Intersections` (`esriGeometryPoint`)
- Owner: `jferguson35`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
