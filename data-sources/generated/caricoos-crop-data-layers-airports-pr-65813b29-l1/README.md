# Caricoos CROP Data Layers — Airports PR

WorldWideView Rust data-source package for `arcgis.65813b292a4a.l1`.

ArcGIS FeatureServer layer 'Airports PR' from 'CARICOOS CROP Data Layers'. CARICOOS has published the original layers from the Caribbean Regional Ocean Partnership (CROP) into a web mapping application. These layers were originally developed from a project from DRNA and TNC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65813b292a4a41cab9623436a95c5878
- Service: https://services5.arcgis.com/TQ9qkk0dURXSP7LQ/arcgis/rest/services/CARICOOS_CROP/FeatureServer
- Layer: `Airports PR` (`esriGeometryPoint`)
- Owner: `william.hernandez_UPRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
