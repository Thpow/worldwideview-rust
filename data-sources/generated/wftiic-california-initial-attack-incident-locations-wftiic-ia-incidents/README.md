# WFTIIC California Initial Attack Incident Locations: WFTIIC_IA_INCIDENTS_V1

WorldWideView Rust data-source package for `arcgis.dfebf11773d0.l0`.

ArcGIS FeatureServer layer 'WFTIIC_IA_INCIDENTS_V1' from 'WFTIIC California Initial Attack Incident Locations'. Public point locations for recently reported California wildland fire incidents. Data is sourced from IRWIN, PulsePoint, NOAA NGFS and California Highway Patrol alerts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfebf11773d04ef3ab393e68dc6db401
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/WFTIIC_Initial_Attack_Incident_Locations/FeatureServer
- Layer: `WFTIIC_IA_INCIDENTS_V1` (`esriGeometryPoint`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
