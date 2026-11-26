# Tsunami Map Line Work — XTEZ SAFE Boundary Line

WorldWideView Rust data-source package for `arcgis.72f759d0550a.l0`.

ArcGIS FeatureServer layer 'XTEZ_SAFE_Boundary_Line' from 'TsunamiMapLineWork'. Updates to allow the publi tsunami web map more closely match the printed maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=72f759d0550a4fad914b24d17d6e1ddd
- Service: https://services.arcgis.com/tNJpAOha4mODLkXz/arcgis/rest/services/TsunamiMapLineWork/FeatureServer
- Layer: `XTEZ_SAFE_Boundary_Line` (`esriGeometryPolyline`)
- Owner: `jhayden`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
