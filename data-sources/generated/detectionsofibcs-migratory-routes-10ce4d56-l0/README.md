# Detections Of IB Cs — Migratory Routes

WorldWideView Rust data-source package for `arcgis.10ce4d565e5a.l0`.

ArcGIS FeatureServer layer 'Migratory Routes' from 'DetectionsOfIBCs'. Illegal border crossings by corridors and countries. Source: FRAN and Joint Operations data as of 2nd OCT 2026

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10ce4d565e5a47c8b2ecfcc2054d4a9f
- Service: https://services9.arcgis.com/dujMioKFm7jZpirQ/arcgis/rest/services/DetectionsOfIBCs/FeatureServer
- Layer: `Migratory Routes` (`esriGeometryPoint`)
- Owner: `rau_gis_frontex`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
