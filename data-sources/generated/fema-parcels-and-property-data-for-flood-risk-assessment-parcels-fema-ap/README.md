# FEMA Parcels and Property Data for Flood Risk Assessment — Parcels FEMA App

WorldWideView Rust data-source package for `arcgis.607db8c80d33.l0`.

ArcGIS FeatureServer layer 'Parcels FEMA App' from 'FEMA Parcels and Property Data for Flood Risk Assessment'. This service integrates parcel and tax roll data to support FEMA flood risk assessments and property ownership identification within a defined geographic area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=607db8c80d334686885726a8cf336386
- Service: https://services.arcgis.com/JMAJrTsHNLrSsWf5/arcgis/rest/services/Parcels_FEMA_App/FeatureServer
- Layer: `Parcels FEMA App` (`esriGeometryPolygon`)
- Owner: `bcgisdata_BCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
