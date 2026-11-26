# New Starts - Wildland Fire Incident Locations (Last 24 Hours) — Incidents

WorldWideView Rust data-source package for `arcgis.86d37ca79589.l0`.

ArcGIS FeatureServer layer 'Incidents' from 'New Starts - Wildland Fire Incident Locations (Last 24 Hours)'. Point locations for wildland fires in the United States reported in the last 24 hours.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=86d37ca795894409883bb46b84c2adb6
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Incident_Locations_Last24h/FeatureServer
- Layer: `Incidents` (`esriGeometryPoint`)
- Owner: `NIFC_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
