# Refugee Tents Network Analysis Results — Refugee Tents

WorldWideView Rust data-source package for `arcgis.cda426f92a71.l0`.

ArcGIS FeatureServer layer 'Refugee_Tents' from 'Refugee_Tents_NetworkAnalysis_Results'. Refugee tent metrics generated from the network analysis. Consisting of results from the service area, origin destination matrix, and location allocation model.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cda426f92a7141e99dd2194dcf6e19bc
- Service: https://services.arcgis.com/LG9Yn2oFqZi5PnO5/arcgis/rest/services/Refugee_Tents_NetworkAnalysis_Results/FeatureServer
- Layer: `Refugee_Tents` (`esriGeometryPolygon`)
- Owner: `vdesrosier_esriaiddev`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
