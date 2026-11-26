# MN Broadband Availability byCounty

WorldWideView Rust data-source package for `arcgis.25f7cdea6f45.l0`.

ArcGIS FeatureServer layer 'MN_BroadbandAvailability_byCounty' from 'MN_DEED_StateAvailDashboard_CountyStateBroadbandAvailability_20251216'. Spatial & tabular data associated with Minnesota's state availability dashboard. County and State. With provider list.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25f7cdea6f454438a237b54beaf3a542
- Service: https://services.arcgis.com/R0IGaIgf2sox9aCY/arcgis/rest/services/MN_StateAvailDashboard_BroadbandAvailability/FeatureServer
- Layer: `MN_BroadbandAvailability_byCounty` (`esriGeometryPolygon`)
- Owner: `bdudek1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
