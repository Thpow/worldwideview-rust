# RMS Crime Incidents

WorldWideView Rust data-source package for `arcgis.8e532daeec11.l0`.

ArcGIS FeatureServer layer 'rms_crime_incidents' from 'RMS Crime Incidents'. RMS Crime Incidents reported by the Detroit Police Department (DPD) in the city of Detroit since December 2016.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e532daeec1149879bd5e67fdd9c8be0
- Service: https://services2.arcgis.com/qvkbeam7Wirps6zC/arcgis/rest/services/RMS_Crime_Incidents/FeatureServer
- Layer: `rms_crime_incidents` (`esriGeometryPoint`)
- Owner: `topsoil.integration_detroitmi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
