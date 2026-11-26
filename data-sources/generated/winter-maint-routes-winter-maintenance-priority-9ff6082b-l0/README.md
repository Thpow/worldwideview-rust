# Winter Maint Routes — Winter Maintenance Priority

WorldWideView Rust data-source package for `arcgis.9ff6082bf00a.l0`.

ArcGIS FeatureServer layer 'Winter Maintenance Priority' from 'Winter_Maint_Routes'. Map shows the 2025-2026 Winter Road Maintenance Priority. Snow plowing priority is shown by a specific priority level and color.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9ff6082bf00a4a26afac3eca977c3d88
- Service: https://services.arcgis.com/r4A0V7UzH9fcLVvv/arcgis/rest/services/Winter_Maint_Routes/FeatureServer
- Layer: `Winter Maintenance Priority` (`esriGeometryPolyline`)
- Owner: `AKDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
