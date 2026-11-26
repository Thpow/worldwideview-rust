# Daily Raleigh Police Incidents: Incidents

WorldWideView Rust data-source package for `arcgis.693811eb361f.l0`.

ArcGIS FeatureServer layer 'Incidents' from 'Daily Raleigh Police Incidents'. Raleigh Police Department incidents reported yesterday using the National Incident Based Reporting System (NIBRS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=693811eb361f4da286891eca1fae5943
- Service: https://services.arcgis.com/v400IkDOw1ad7Yad/arcgis/rest/services/Daily_Police_Incidents/FeatureServer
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
