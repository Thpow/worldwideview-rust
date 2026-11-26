# AICC Dashboards Data — AICC Dashboard

WorldWideView Rust data-source package for `arcgis.9dc249c51308.l0`.

ArcGIS FeatureServer layer 'AICC_Dashboard' from 'AICC Dashboards Data'. This feature service is used for the Alaska Interagency Coordination Center Dashboards. It was developed specifically for use in the Alaska Interagency Coordination Center Dashboards and may not suit other needs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9dc249c5130845b29e96e4474c045978
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/AICC_Dashboards_Data/FeatureServer
- Layer: `AICC_Dashboard` (`esriGeometryPolygon`)
- Owner: `USWFS_AK_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
