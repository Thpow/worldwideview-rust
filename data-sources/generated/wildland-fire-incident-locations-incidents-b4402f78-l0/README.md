# Wildland Fire Incident Locations — Incidents

WorldWideView Rust data-source package for `arcgis.b4402f7887ca.l0`.

ArcGIS FeatureServer layer 'Incidents' from 'Wildland Fire Incident Locations'. Operational fire occurrence data as reported to the IRWIN system. This data represents a snapshot in time of what was known for each incident during the operational period of the fire. It is preserved as operational information but is not QA/QC’d after a fire is declared out and may vary from the authoritative InFORM Fire Occurrence Data Locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4402f7887ca4ea9a6189443f220ef28
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Incident_Locations/FeatureServer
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
