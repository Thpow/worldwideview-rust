# California International Airshow 2025 Data — Air Ops Polylines

WorldWideView Rust data-source package for `arcgis.b6e33feb2ace.l6`.

ArcGIS FeatureServer layer 'AirOpsPolylines' from 'California International Airshow 2025 Data'. The feature service used in the California International Airshow App. Currently in a development phase.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b6e33feb2ace47efae13833fe87ca44c
- Service: https://services2.arcgis.com/uoH0krU6mYNGfwti/arcgis/rest/services/California_International_Airshow_2025_Data/FeatureServer
- Layer: `AirOpsPolylines` (`esriGeometryPolyline`)
- Owner: `tony@ci.salinas.ca.us_Salinas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
