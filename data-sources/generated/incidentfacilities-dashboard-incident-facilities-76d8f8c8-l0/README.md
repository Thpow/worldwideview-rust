# Incident Facilities dashboard — Incident Facilities

WorldWideView Rust data-source package for `arcgis.76d8f8c88db7.l0`.

ArcGIS FeatureServer layer 'Incident Facilities' from 'IncidentFacilities_dashboard'. A feature layer view used to monitor locations where specific facilities such as command posts, staging areas, base and camps related to an incident are placed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=76d8f8c88db74da5bb5f627fa2fa3727
- Service: https://services2.arcgis.com/Rj8QhN9Wb2hxHgpN/arcgis/rest/services/IncidentFacilities_dashboard_913eb0fb75d849f5aceff5fe6ffcf4bd/FeatureServer
- Layer: `Incident Facilities` (`esriGeometryPoint`)
- Owner: `ericqueller`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
