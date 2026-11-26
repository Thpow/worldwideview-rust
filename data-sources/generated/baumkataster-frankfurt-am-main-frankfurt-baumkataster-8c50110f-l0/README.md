# Baumkataster - Frankfurt am Main — Frankfurt Baumkataster

WorldWideView Rust data-source package for `arcgis.8c50110f190e.l0`.

ArcGIS FeatureServer layer 'Frankfurt_Baumkataster' from 'Baumkataster - Frankfurt am Main'. Baumbestand in Frankfurt am Main. Stand: 02.2025

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c50110f190e43599baf50701aaff13a
- Service: https://services2.arcgis.com/jUpNdisbWqRpMo35/arcgis/rest/services/FFM_Baumkataster/FeatureServer
- Layer: `Frankfurt_Baumkataster` (`esriGeometryPoint`)
- Owner: `esri_DE_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
