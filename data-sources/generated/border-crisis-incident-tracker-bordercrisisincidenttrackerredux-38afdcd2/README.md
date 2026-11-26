# Border Crisis Incident Tracker — Border Crisis Incident Tracker REDUX

WorldWideView Rust data-source package for `arcgis.38afdcd24658.l0`.

ArcGIS FeatureServer layer 'BorderCrisisIncidentTrackerREDUX' from 'Border Crisis Incident Tracker'. Working product intended to geolocate and catalog all of the kinetic activities and incident related to the crisis at the Southern US Border.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38afdcd2465849b4824ee19b444df7a5
- Service: https://services.arcgis.com/OeCRCKr7XFYQNdyJ/arcgis/rest/services/Border_Crisis_Incident_Tracker/FeatureServer
- Layer: `BorderCrisisIncidentTrackerREDUX` (`esriGeometryPoint`)
- Owner: `s2underground_2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
