# Raleigh Police Incidents (NIBRS) — Incidents

WorldWideView Rust data-source package for `arcgis.24c0b37fa9bb.l0`.

ArcGIS FeatureServer layer 'Incidents' from 'Raleigh Police Incidents (NIBRS)'. Raleigh Police Department incidents since June 2014, reported using the National Incident Based Reporting System (NIBRS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24c0b37fa9bb4e16ba8bcaa7e806c615
- Service: https://services.arcgis.com/v400IkDOw1ad7Yad/arcgis/rest/services/Police_Incidents/FeatureServer
- Layer: `Incidents` (`esriGeometryPoint`)
- Owner: `OpenData_ral`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
