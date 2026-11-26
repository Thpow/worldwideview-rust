# Project Connect - July 2020 — Green Line Stations

WorldWideView Rust data-source package for `arcgis.1bba3001298e.l2`.

ArcGIS FeatureServer layer 'GreenLineStations' from 'Project Connect - July 2020'. Cap Metro Proposed Project Connect Alignment and Conceptual Stop Locations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1bba3001298e4e01a621d6d97c5c7079
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/Project_Connect/FeatureServer
- Layer: `GreenLineStations` (`esriGeometryPoint`)
- Owner: `Rachel.Tepper@austintexas.gov_austin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
