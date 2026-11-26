# Debris Pickup Status By Zone — Inspection Zone Debris Status

WorldWideView Rust data-source package for `arcgis.b3fb688a60cf.l0`.

ArcGIS FeatureServer layer 'InspectionZone_DebrisStatus' from 'Debris Pickup Status By Zone'. Current status of Pinellas County Public Works debris management zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3fb688a60cf4a9f8d0a419029c508f4
- Service: https://services.arcgis.com/f5HgUpxURgEzTccH/arcgis/rest/services/Debris_Pickup_Status_By_Zone_new/FeatureServer
- Layer: `InspectionZone_DebrisStatus` (`esriGeometryPolygon`)
- Owner: `bcc105092@bcc.pinellas.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
