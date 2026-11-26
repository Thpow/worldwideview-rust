# EGP Active Incidents (Public) — Incidents

WorldWideView Rust data-source package for `arcgis.c194f3839509.l0`.

ArcGIS FeatureServer layer 'Incidents' from 'EGP Active Incidents (Public)'. EGP Active Incidents is an aggregated view of Active Wildland Fire Incidents sourced from IRWIN, SIT-209, IMSR, WFIGS, and NIFS to provide key indicators on large fires, emerging fires, prescribed fires, and Wildland Fires not in the IMSR. Additionally, detailed attributes are included for incident information including identifiers, acres, dates, c

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c194f38395094d9f85b6d6d395f4f9dc
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/EGP_Active_Incidents_Prod_Public_View/FeatureServer
- Layer: `Incidents` (`esriGeometryPoint`)
- Owner: `egp_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
