# Gatineau MED — Shelters

WorldWideView Rust data-source package for `arcgis.c4ca158574c9.l0`.

ArcGIS FeatureServer layer 'Shelters' from 'Gatineau MED'. This is an EXAMPLE ONLY of a minimum essential dataset (MED) for Gatinaeu Park in Quebec, CA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4ca158574c9484da1a41d07f8ad3723
- Service: https://services.arcgis.com/0ZRg6WRC7mxSLyKX/arcgis/rest/services/Gatineau_MED/FeatureServer
- Layer: `Shelters` (`esriGeometryPoint`)
- Owner: `pdoherty_napsg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
