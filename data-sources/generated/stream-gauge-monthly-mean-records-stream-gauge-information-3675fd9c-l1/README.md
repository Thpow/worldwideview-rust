# Stream Gauge Monthly Mean Records — Stream Gauge Information

WorldWideView Rust data-source package for `arcgis.3675fd9cefbc.l1`.

ArcGIS FeatureServer layer 'Stream Gauge Information' from 'Stream Gauge Monthly Mean Records'. This feature service combines stream gauge locations with monthly mean streamflow records for monitored sites in western Washington. It supports viewing gauge metadata, ownership, and historical measurement summaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3675fd9cefbc412f84963ebb80a5fb01
- Service: https://services6.arcgis.com/Xtfy79A56GMM2RrJ/arcgis/rest/services/StreamGaugeMM/FeatureServer
- Layer: `Stream Gauge Information` (`esriGeometryPoint`)
- Owner: `daniel.jager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
