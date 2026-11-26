# 2026 Wildland Fire Incident Locations to Date — Incidents

WorldWideView Rust data-source package for `arcgis.405814902c9e.l0`.

ArcGIS FeatureServer layer 'Incidents' from '2026 Wildland Fire Incident Locations to Date'. Point locations for all reported wildland fires in the United States in 2026 to date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=405814902c9e411cb4384c49d694e82b
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Incident_Locations_YearToDate/FeatureServer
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
