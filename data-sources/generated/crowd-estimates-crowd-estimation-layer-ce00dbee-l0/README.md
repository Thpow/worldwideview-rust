# Crowd Estimates — Crowd Estimation Layer

WorldWideView Rust data-source package for `arcgis.ce00dbee9058.l0`.

ArcGIS FeatureServer layer 'Crowd Estimation Layer' from 'Crowd Estimates'. Layer configured to support crowd estimations using the Jacobs Method. For pre-planning activities associated with sporting events, special events, protests, or other situations where citizens gather in open spaces.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce00dbee9058459d8f91b9f049cbd476
- Service: https://services1.arcgis.com/fGahaSQSAcHXfi8G/arcgis/rest/services/Crowd_Estimates/FeatureServer
- Layer: `Crowd Estimation Layer` (`esriGeometryPolygon`)
- Owner: `AdminModelLE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
