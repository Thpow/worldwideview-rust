# IMSR_Incident_Locations View: Current: IMSR_Incident_Locations

WorldWideView Rust data-source package for `arcgis.20c1f27e9db9.l0`.

ArcGIS FeatureServer layer 'IMSR_Incident_Locations' from 'IMSR_Incident_Locations View: Current'. A filtered subset of the most recent (current) incident locations and attributes from the IMSR incident locations (points) provided by the National Interagency Coordination Center (NICC) for the published IMSR PDF documents.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=20c1f27e9db94bc2a2ae1b183e4620d6
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/IMSR_Incident_Locations_Most_Recent_View/FeatureServer
- Layer: `IMSR_Incident_Locations` (`esriGeometryPoint`)
- Owner: `BLM_NIFC_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
